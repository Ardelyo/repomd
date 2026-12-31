//! Decides how much of each file to show so the whole output fits the token budget.
//!
//! Every file starts at the preset's level, or complete without a preset. If that does not fit,
//! all files first get their smallest form, then the most important ones are upgraded again
//! while there is room. The final text is measured, so the budget is a hard limit.

use crate::compress::{compress, Compressed, Context};
use crate::discover::{extension, FileRole, ScoredFile};
use crate::ingest::Scan;
use crate::render::{self, Block, Overview};
use crate::{count_tokens, syntax, FileDetail, GenerationStats, Omission, OmitReason, Preset};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

pub struct Options {
    pub project: String,
    /// `None` chooses the detail per file, as much as the budget allows.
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
fn known_names(files: &[ScoredFile]) -> HashMap<&'static str, HashSet<String>> {
    let per_file: Vec<(&'static str, HashSet<String>)> = files
        .par_iter()
        .map(|f| {
            let ext = extension(&f.path);
            (syntax::family(&ext), syntax::definitions(&f.content, &ext).into_iter().collect())
        })
        .collect();
    let mut seen: HashMap<(&'static str, String), usize> = HashMap::new();
    for (family, names) in per_file {
        for name in names {
            *seen.entry((family, name)).or_default() += 1;
        }
    }
    // Names such as `new`, `get` or `render` exist everywhere and would point nowhere.
    let mut known: HashMap<&'static str, HashSet<String>> = HashMap::new();
    for ((family, name), files) in seen {
        if name.chars().count() >= 4 && files <= 2 {
            known.entry(family).or_default().insert(name);
        }
    }
    known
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

/// The most detailed level a file may get. Automatic mode starts from full files.
fn start_level(file: &ScoredFile, preset: Option<Preset>, has_focus: bool) -> u8 {
    match (has_focus, file.focused, preset) {
        (true, true, _) => 1,
        // With a focus, everything else is context.
        (true, false, None) => 2,
        (true, false, Some(p)) => p.level().max(3),
        (false, _, None) => 1,
        (false, _, Some(p)) => p.level(),
    }
}

pub fn build(scan: Scan, options: &Options) -> anyhow::Result<Planned> {
    let Scan { files, mut omitted, .. } = scan;
    let known = known_names(&files);
    let cx = Context { known: &known, include_tests: options.include_tests };
    let secrets_removed = files.iter().map(|f| f.redacted).sum();
    let focus_files: Vec<String> = files.iter().filter(|f| f.focused).map(|f| f.path.clone()).collect();
    let has_focus = options.focus.is_some();

    // First see whether everything fits at the most detailed level that is allowed.
    let mut items: Vec<Item> = files
        .into_par_iter()
        .map(|file| {
            let level = start_level(&file, options.preset, has_focus);
            let variants = variants(&file, level, level, &cx);
            Item { source_tokens: count_tokens(&file.content), file, variants, chosen: Some(0) }
        })
        .collect();

    let shown: Vec<&ScoredFile> = items.iter().map(|i| &i.file).collect();
    let mut preset = options.preset.or(Some(Preset::Light));
    let mut overview = Overview::new(options, preset, &shown);
    let wanted: usize = items.iter().map(Item::cost).sum();
    let mut frame = frame_budget(options.budget, wanted);
    let mut markdown = write(&overview, &items, &omitted, frame);
    let mut total = count_tokens(&markdown);
    let mut full_preset = total;

    if total > options.budget {
        let short_frame = count_tokens(&write(&overview, &items, &omitted, 0)).saturating_sub(wanted);
        // The advice has to hold when it is followed, so leave the same margin as the packing below.
        full_preset = wanted + short_frame + (wanted + short_frame) / 40;

        preset = options.preset;
        overview = Overview::new(options, preset, &shown);
        frame = options.budget / 8;
        items.par_iter_mut().for_each(|item| {
            let level = start_level(&item.file, options.preset, has_focus);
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
        preset_name: preset.map_or("auto", Preset::name).to_string(),
        preset_level: preset.map_or(0, Preset::level),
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

/// Chooses a variant for every item. `items` are in order of importance.
fn pack(items: &mut [Item], room: usize) {
    let mut used = 0;
    items.iter_mut().for_each(|i| i.chosen = None);

    // Breadth first: every file in its smallest form. If not even that fits, code comes before
    // documentation and settings, a file with a huge outline waits, and some room stays free
    // for detail in the important files.
    let smallest: usize = items.iter().map(|i| i.variants[i.variants.len() - 1].tokens).sum();
    if smallest <= room {
        add_smallest(items, &mut used, room, room, |_| true);
    } else {
        add_smallest(items, &mut used, room * 6 / 10, room / 40, is_code);
        add_smallest(items, &mut used, room * 6 / 10, room / 5, is_code);
        add_smallest(items, &mut used, room * 7 / 10, room / 40, |_| true);
    }

    // Then depth: what the user asked about, signatures for all code, bodies, and last full text.
    upgrade(items, &mut used, room, 1, |f| f.focused);
    upgrade(items, &mut used, room, 3, is_code);
    upgrade(items, &mut used, room, 2, is_code);
    upgrade(items, &mut used, room, 1, |_| true);
    add_smallest(items, &mut used, room, room, |_| true);
}

fn is_code(file: &ScoredFile) -> bool {
    matches!(file.role, FileRole::CoreLogic | FileRole::EntryPoint | FileRole::Interface | FileRole::Schema)
}

fn add_smallest(
    items: &mut [Item],
    used: &mut usize,
    limit: usize,
    largest: usize,
    matches: impl Fn(&ScoredFile) -> bool,
) {
    for item in items.iter_mut().filter(|i| i.chosen.is_none() && (i.file.focused || matches(&i.file))) {
        let last = item.variants.len() - 1;
        let cost = item.variants[last].tokens;
        if *used + cost <= limit && (cost <= largest || item.file.focused) {
            item.chosen = Some(last);
            *used += cost;
        }
    }
}

/// Gives matching files the most detailed variant from `level` on that still fits.
fn upgrade(items: &mut [Item], used: &mut usize, room: usize, level: u8, matches: impl Fn(&ScoredFile) -> bool) {
    for item in items.iter_mut().filter(|i| matches(&i.file)) {
        let Some(current) = item.chosen else { continue };
        // One huge file must not use up the room of many others, unless the user asked for it.
        let limit = if item.file.focused { room } else { room / 4 };
        let cost = item.variants[current].tokens;
        let better = (0..current).find(|v| {
            let variant = &item.variants[*v];
            variant.level >= level && variant.tokens <= limit && *used - cost + variant.tokens <= room
        });
        if let Some(better) = better {
            *used = *used - cost + item.variants[better].tokens;
            item.chosen = Some(better);
        }
    }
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

fn write(overview: &Overview, items: &[Item], omitted: &[Omission], frame_tokens: usize) -> String {
    let source: usize = items.iter().filter(|i| i.chosen.is_some()).map(|i| i.source_tokens).sum();
    render::document(overview, &blocks(items), omitted, source, frame_tokens)
}
