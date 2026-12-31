//! Decides how much of each file to show so the whole output fits the token budget.
//!
//! Every file starts at the preset's level. If that does not fit, all files first get their
//! smallest form in order of importance, then the most important ones are upgraded again
//! while there is room. The final text is measured, so the budget is a hard limit.

use crate::compress::{compress, Compressed, Context};
use crate::discover::{extension, ScoredFile};
use crate::ingest::Scan;
use crate::render::{self, Block, Overview};
use crate::{count_tokens, syntax, FileDetail, GenerationStats, Omission, OmitReason, Preset};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

pub struct Options {
    pub project: String,
    /// `None` picks the most detailed preset that fits the budget.
    pub preset: Option<Preset>,
    pub budget: usize,
    pub include_tests: bool,
    pub focus: Option<String>,
}

pub struct Planned {
    pub markdown: String,
    pub stats: GenerationStats,
}

/// One file rendered at one level.
struct Variant {
    level: u8,
    detail: &'static str,
    text: String,
    tokens: usize,
}

struct Item {
    file: ScoredFile,
    source_tokens: usize,
    /// From most to least detailed; never empty.
    variants: Vec<Variant>,
    chosen: Option<usize>,
}

impl Item {
    /// The most detailed variant that is not more detailed than `level`.
    fn at_level(&self, level: u8) -> usize {
        self.variants.iter().rposition(|v| v.level <= level).unwrap_or(0)
    }

    fn cost(&self) -> usize {
        self.chosen.map_or(0, |v| self.variants[v].tokens)
    }
}

/// Moves files that match to the omitted list.
pub fn omit_where(scan: &mut Scan, reason: OmitReason, matches: impl Fn(&ScoredFile) -> bool) {
    let mut position: Vec<Option<usize>> = Vec::with_capacity(scan.files.len());
    let mut kept = 0;
    for file in &scan.files {
        let keep = !matches(file);
        position.push(keep.then_some(kept));
        kept += keep as usize;
    }
    let files = std::mem::take(&mut scan.files);
    let imports = std::mem::take(&mut scan.imports);
    for ((file, targets), new) in files.into_iter().zip(imports).zip(&position) {
        if new.is_some() {
            scan.files.push(file);
            scan.imports.push(targets.iter().filter_map(|t| position[*t]).collect());
        } else {
            scan.omitted.push(Omission { path: file.path, reason });
        }
    }
}

/// Function and type names that identify something in this repository.
fn known_names(files: &[ScoredFile]) -> HashSet<String> {
    let per_file: Vec<HashSet<String>> =
        files.par_iter().map(|f| syntax::definitions(&f.content, &extension(&f.path)).into_iter().collect()).collect();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for name in per_file.into_iter().flatten() {
        *seen.entry(name).or_default() += 1;
    }
    // Names such as `new`, `get` or `render` exist everywhere and would point nowhere.
    seen.into_iter().filter(|(name, files)| name.chars().count() >= 4 && *files <= 2).map(|(name, _)| name).collect()
}

fn variants(file: &ScoredFile, from: u8, to: u8, cx: &Context) -> Vec<Variant> {
    let mut out: Vec<Variant> = Vec::new();
    for level in from..=to {
        let Compressed { text, detail } = compress(&file.path, &file.content, file.role, level, cx);
        let tokens = count_tokens(&render::file_block(file, detail, &text));
        // A level that does not save anything is not worth offering.
        if out.last().is_none_or(|v| tokens < v.tokens) {
            out.push(Variant { level, detail, text, tokens });
        }
    }
    out
}

fn start_level(file: &ScoredFile, preset: Preset, has_focus: bool) -> u8 {
    match (has_focus, file.focused) {
        (true, true) => 1,
        // With a focus, everything else is context: signatures are enough.
        (true, false) => preset.level().max(3),
        (false, _) => preset.level(),
    }
}

pub fn build(scan: Scan, options: &Options) -> anyhow::Result<Planned> {
    let Scan { files, mut omitted, .. } = scan;
    let known = known_names(&files);
    let cx = Context { known: &known, include_tests: options.include_tests };
    let secrets_removed = files.iter().map(|f| f.redacted).sum();
    let focus_files: Vec<String> = files.iter().filter(|f| f.focused).map(|f| f.path.clone()).collect();

    let has_focus = options.focus.is_some();

    let mut items: Vec<Item> = files
        .into_par_iter()
        .map(|file| {
            // Without a budget problem only one level is needed; automatic mode has to compare them.
            let (from, to) = match options.preset {
                Some(p) => (start_level(&file, p, has_focus), start_level(&file, p, has_focus)),
                None => (start_level(&file, Preset::Light, has_focus), 4),
            };
            let variants = variants(&file, from, to, &cx);
            Item { source_tokens: count_tokens(&file.content), file, variants, chosen: Some(0) }
        })
        .collect();

    let short_frame = |preset: Preset, items: &[Item], omitted: &[Omission]| {
        let overview = Overview::new(options, preset, &items.iter().map(|i| &i.file).collect::<Vec<_>>());
        count_tokens(&write(&overview, items, omitted, 0)) - count_tokens(&write_body(items))
    };
    let preset = options.preset.unwrap_or_else(|| {
        Preset::ALL
            .into_iter()
            .find(|p| {
                items.iter_mut().for_each(|i| i.chosen = Some(i.at_level(start_level(&i.file, *p, has_focus))));
                let files: usize = items.iter().map(Item::cost).sum();
                files + short_frame(*p, &items, &omitted) + options.budget / 50 <= options.budget
            })
            // Nothing fits completely: mix levels, starting from the balanced one.
            .unwrap_or_default()
    });
    items.iter_mut().for_each(|i| i.chosen = Some(i.at_level(start_level(&i.file, preset, has_focus))));

    let overview = Overview::new(options, preset, &items.iter().map(|i| &i.file).collect::<Vec<_>>());
    let wanted: usize = items.iter().map(Item::cost).sum();
    let mut frame = frame_budget(options.budget, wanted);
    let mut markdown = write(&overview, &items, &omitted, frame);
    let mut total = count_tokens(&markdown);
    let mut full_preset = total;

    if total > options.budget {
        full_preset = wanted + short_frame(preset, &items, &omitted) + options.budget / 50;
        frame = options.budget / 8;
        items.par_iter_mut().for_each(|item| {
            let level = start_level(&item.file, preset, has_focus);
            item.variants = variants(&item.file, level, 4, &cx);
        });
        pack(&mut items, options.budget.saturating_sub(frame + options.budget / 50));

        loop {
            let left_out: Vec<Omission> = items
                .iter()
                .filter(|i| i.chosen.is_none())
                .map(|i| Omission { path: i.file.path.clone(), reason: OmitReason::Budget })
                .chain(omitted.iter().cloned())
                .collect();
            markdown = write(&overview, &items, &left_out, frame);
            total = count_tokens(&markdown);
            if total <= options.budget {
                omitted = left_out;
                break;
            }
            // Joining blocks can cost a few extra tokens: shrink the frame, then the least important file.
            if frame > 150 {
                frame = frame * 3 / 4;
            } else if let Some(item) = items.iter_mut().rev().find(|i| i.chosen.is_some()) {
                let next = item.chosen.unwrap() + 1;
                item.chosen = (next < item.variants.len()).then_some(next);
            } else {
                anyhow::bail!("Even the overview does not fit {} tokens, use a larger budget", options.budget);
            }
        }
    }

    let included: Vec<&Item> = items.iter().filter(|i| i.chosen.is_some()).collect();
    let stats = GenerationStats {
        project: options.project.clone(),
        files_scanned: included.len() + omitted.len(),
        files_included: included.len(),
        files_omitted: omitted.len(),
        total_tokens: total,
        source_tokens: included.iter().map(|i| i.source_tokens).sum(),
        token_budget: options.budget,
        tokens_for_full_preset: full_preset.max(total),
        preset_name: preset.name().to_string(),
        preset_level: preset.level(),
        automatic_preset: options.preset.is_none(),
        processing_time_ms: 0,
        output_bytes: markdown.len(),
        secrets_removed,
        focus_files,
        file_details: included
            .iter()
            .map(|i| {
                let v = &i.variants[i.chosen.unwrap()];
                FileDetail {
                    path: i.file.path.clone(),
                    role: i.file.role.label().to_string(),
                    score: i.file.score,
                    used_by: i.file.used_by,
                    detail: v.detail.to_string(),
                    compression_level: v.level,
                    source_tokens: i.source_tokens,
                    tokens: v.tokens,
                }
            })
            .collect(),
        omitted,
    };
    Ok(Planned { markdown, stats })
}

/// Room for the overview, file tree and list of omissions when everything else fits.
fn frame_budget(budget: usize, files: usize) -> usize {
    budget.saturating_sub(files + budget / 50).max(budget / 8)
}

/// `items` are in order of importance.
fn pack(items: &mut [Item], room: usize) {
    let mut used = 0;
    items.iter_mut().for_each(|i| i.chosen = None);

    // Breadth first, but leave room so the most important files can be more than an outline.
    // A file with a huge outline waits until the others had their turn.
    let add_smallest = |items: &mut [Item], used: &mut usize, limit: usize, largest: usize| {
        for item in items.iter_mut().filter(|i| i.chosen.is_none()) {
            let smallest = item.variants.len() - 1;
            let cost = item.variants[smallest].tokens;
            if *used + cost <= limit && (cost <= largest || item.file.focused) {
                item.chosen = Some(smallest);
                *used += cost;
            }
        }
    };
    add_smallest(items, &mut used, room * 6 / 10, room / 40);
    add_smallest(items, &mut used, room * 7 / 10, room / 10);

    // One huge file must not push out many useful ones, unless it is what the user asked about.
    let share = room / 4;
    for item in items.iter_mut() {
        let Some(current) = item.chosen else { continue };
        let limit = if item.file.focused { room } else { share };
        let cost = item.variants[current].tokens;
        let better = (0..current).find(|v| {
            let tokens = item.variants[*v].tokens;
            tokens <= limit && used - cost + tokens <= room
        });
        if let Some(better) = better {
            used = used - cost + item.variants[better].tokens;
            item.chosen = Some(better);
        }
    }
    add_smallest(items, &mut used, room, room);
}

fn blocks(items: &[Item]) -> Vec<Block<'_>> {
    items
        .iter()
        .filter_map(|i| {
            let v = &i.variants[i.chosen?];
            Some(Block { file: &i.file, detail: v.detail, text: &v.text })
        })
        .collect()
}

fn write_body(items: &[Item]) -> String {
    render::body(&blocks(items))
}

fn write(overview: &Overview, items: &[Item], omitted: &[Omission], frame_tokens: usize) -> String {
    let source: usize = items.iter().filter(|i| i.chosen.is_some()).map(|i| i.source_tokens).sum();
    render::document(overview, &blocks(items), omitted, source, frame_tokens)
}
