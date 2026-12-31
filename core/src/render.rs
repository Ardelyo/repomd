//! Writes the Markdown document: what the project is, where things are, then the files.

use crate::discover::{file_name, language, FileRole, ScoredFile};
use crate::plan::Options;
use crate::{count_tokens, Omission, OmitReason, Preset};
use std::collections::{BTreeMap, HashMap};

const MARKER: &str = "<!-- repomd:output -->";

/// So a `repo.md` left in the repository is never fed back into the next run.
pub fn is_own_output(text: &str) -> bool {
    let head: String = text.chars().take(200).collect();
    head.starts_with(MARKER)
        || head.trim_start().starts_with("<manifest>\n  <repository_details>")
        || head.trim_start().starts_with("<context_metadata>")
}

pub struct Block<'a> {
    pub file: &'a ScoredFile,
    pub detail: &'a str,
    pub text: &'a str,
}

/// Facts about the project that do not depend on what fits.
pub struct Overview {
    project: String,
    preset: Option<Preset>,
    focus: Option<String>,
    languages: String,
    version: Option<String>,
    dependencies: Vec<String>,
    entry_points: Vec<String>,
    most_used: Vec<String>,
}

impl Overview {
    pub fn new(options: &Options, preset: Option<Preset>, files: &[&ScoredFile]) -> Self {
        let mut bytes: HashMap<&str, usize> = HashMap::new();
        for file in files {
            let is_code = !matches!(file.role, FileRole::Documentation | FileRole::DataFile | FileRole::Config);
            if let Some((name, _)) = language(&file.path).filter(|_| is_code) {
                *bytes.entry(name).or_default() += file.content.len();
            }
        }
        let total: usize = bytes.values().sum::<usize>().max(1);
        let mut languages: Vec<(&str, usize)> =
            bytes.into_iter().map(|(n, b)| (n, b * 100 / total)).filter(|(_, p)| *p > 0).collect();
        languages.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

        let (version, dependencies) = manifest(files);
        let mut used: Vec<&&ScoredFile> = files.iter().filter(|f| f.used_by >= 2).collect();
        used.sort_by(|a, b| b.used_by.cmp(&a.used_by).then_with(|| a.path.cmp(&b.path)));
        Overview {
            project: options.project.clone(),
            preset,
            focus: options.focus.clone(),
            languages: languages.iter().take(5).map(|(n, p)| format!("{n} {p}%")).collect::<Vec<_>>().join(", "),
            version,
            dependencies,
            entry_points: files
                .iter()
                .filter(|f| f.role == FileRole::EntryPoint)
                .take(6)
                .map(|f| f.path.clone())
                .collect(),
            most_used: used.iter().take(6).map(|f| format!("{} ({})", f.path, f.used_by)).collect(),
        }
    }
}

/// Version and direct dependencies of the project. The manifests nearest to the root describe it;
/// deeper ones belong to examples or parts of it.
fn manifest(files: &[&ScoredFile]) -> (Option<String>, Vec<String>) {
    let mut found: Vec<(usize, &str, Option<String>, Vec<String>)> = files
        .iter()
        .filter_map(|f| {
            let (version, dependencies) = read_manifest(file_name(&f.path), &f.content)?;
            Some((f.path.matches('/').count(), f.path.as_str(), version, dependencies))
        })
        .collect();
    found.sort();

    let version = found.iter().filter(|m| m.0 == 0).find_map(|m| m.2.clone());
    let depth = found.iter().find(|m| !m.3.is_empty()).map(|m| m.0);
    let mut dependencies: Vec<String> = Vec::new();
    for name in found.into_iter().filter(|m| Some(m.0) == depth).flat_map(|m| m.3) {
        if !name.is_empty() && !name.starts_with("@types/") && !dependencies.contains(&name) {
            dependencies.push(name);
        }
    }
    dependencies.truncate(15);
    (version, dependencies)
}

fn read_manifest(name: &str, content: &str) -> Option<(Option<String>, Vec<String>)> {
    // "flask>=3.0; python_version > '3.8'" names flask.
    let bare = |s: &str| {
        let s = s.trim();
        s[..s.find(|c: char| !(c.is_alphanumeric() || "-_.".contains(c))).unwrap_or(s.len())].to_string()
    };
    Some(match name {
        "package.json" | "composer.json" => {
            let json: serde_json::Value = serde_json::from_str(content).ok()?;
            let names = ["dependencies", "require"].iter().filter_map(|k| json[*k].as_object());
            (json["version"].as_str().map(String::from), names.flat_map(|m| m.keys().cloned()).collect())
        }
        "Cargo.toml" | "pyproject.toml" => {
            let toml: toml::Table = content.parse().ok()?;
            let package = toml.get("package").or_else(|| toml.get("project"));
            let version = package.and_then(|p| p.get("version")).and_then(|v| v.as_str()).map(String::from);
            let table = toml.get("dependencies").and_then(|d| d.as_table());
            let listed = package.and_then(|p| p.get("dependencies")).and_then(|d| d.as_array());
            let mut names: Vec<String> = table.into_iter().flat_map(|t| t.keys().cloned()).collect();
            names.extend(listed.into_iter().flatten().filter_map(|d| d.as_str()).map(bare));
            (version, names)
        }
        "requirements.txt" => (None, content.lines().filter(|l| !l.starts_with(['#', '-'])).map(bare).collect()),
        "go.mod" => {
            let direct = content.lines().map(str::trim).filter(|l| l.contains(" v") && !l.contains("// indirect"));
            let names = direct.filter_map(|l| l.trim_start_matches("require ").split(' ').next());
            (None, names.map(String::from).collect())
        }
        _ => return None,
    })
}

fn rounded(n: usize) -> String {
    if n >= 10_000 {
        format!("{}k", (n + 500) / 1000)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1000.0)
    } else {
        n.to_string()
    }
}

/// Heading, one line of context, and the content in a fence longer than any fence inside it.
pub fn file_block(file: &ScoredFile, detail: &str, text: &str) -> String {
    let mut about = vec![file.role.label().to_string(), detail.to_string()];
    if file.used_by > 0 {
        about.push(format!("used by {} file{}", file.used_by, if file.used_by == 1 { "" } else { "s" }));
    }
    let longest = text.lines().map(|l| l.trim_start().chars().take_while(|c| *c == '`').count()).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    let tag = language(&file.path).map_or("", |l| l.1);
    format!("### {}\n{}\n{fence}{tag}\n{text}\n{fence}\n\n", file.path, about.join(" · "))
}

fn body(blocks: &[Block]) -> String {
    blocks.iter().map(|b| file_block(b.file, b.detail, b.text)).collect()
}

/// Picks the richest frame (overview, tree, omissions) that stays within `frame_tokens`.
pub fn document(
    overview: &Overview,
    blocks: &[Block],
    omitted: &[Omission],
    source_tokens: usize,
    frame_tokens: usize,
) -> String {
    let body = body(blocks);
    let body_tokens = count_tokens(&body);
    let mut best = None;
    for names in [usize::MAX, 400, 150, 60, 20, 0] {
        let head = head(overview, blocks, omitted, source_tokens, body_tokens, names);
        let tail = tail(omitted, names);
        let fits = count_tokens(&head) + count_tokens(&tail) <= frame_tokens;
        best = Some((head, tail));
        if fits {
            break;
        }
    }
    let (head, tail) = best.unwrap_or_default();
    format!("{head}{body}{tail}").trim_end().to_string() + "\n"
}

fn head(o: &Overview, blocks: &[Block], omitted: &[Omission], source: usize, body: usize, names: usize) -> String {
    let mut out = format!("{MARKER}\n# {}\n\n", o.project);
    out.push_str(&format!(
        "This is the {} repository in one file, made by repomd. {}.\n",
        o.project,
        match (&o.focus, o.preset) {
            (Some(_), _) =>
                "Files that match the focus come first and are complete, the others are shortened".to_string(),
            (None, Some(p)) => format!("Preset {}: {}", p.name(), p.describe()),
            (None, None) => "The most important files are the most complete, the others are shortened".to_string(),
        }
    ));
    if blocks.iter().any(|b| b.detail != "full") {
        out.push_str("`… 42 lines` marks code that was left out; `calls x` names functions of this repository used there. Ask for the original file when you need the hidden part.\n");
    }
    if let Some(focus) = &o.focus {
        let full: Vec<&str> = blocks.iter().filter(|b| b.file.focused).map(|b| b.file.path.as_str()).collect();
        out.push_str(&format!("Focus \"{focus}\": {}\n", full.join(", ")));
    }

    out.push_str("\n## Overview\n\n");
    let mut fact = |name: &str, value: String| {
        if !value.is_empty() {
            out.push_str(&format!("- {name}: {value}\n"));
        }
    };
    fact("Languages", o.languages.clone());
    fact("Version", o.version.clone().unwrap_or_default());
    fact("Main dependencies", o.dependencies.join(", "));
    fact("Entry points", o.entry_points.join(", "));
    fact("Most imported (by how many files)", o.most_used.join(", "));
    let hidden = omitted.iter().filter(|x| x.reason != OmitReason::Empty).count();
    let left = if hidden > 0 { format!(", {hidden} left out (listed at the end)") } else { String::new() };
    fact("Files", format!("{} shown{left}", blocks.len()));
    fact("Size", format!("about {} tokens, from {} in the original files", rounded(body), rounded(source)));

    if names > 0 && !blocks.is_empty() {
        out.push_str("\n## Structure\n\n");
        let mut dirs: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for block in blocks {
            let name = file_name(&block.file.path);
            dirs.entry(&block.file.path[..block.file.path.len() - name.len()]).or_default().push(name);
        }
        let mut left = names;
        let count = dirs.len();
        for (i, (dir, mut files)) in dirs.into_iter().enumerate() {
            if left == 0 {
                out.push_str(&format!("- … {} more folders\n", count - i));
                break;
            }
            files.sort_unstable();
            let shown = files.len().min(left);
            left -= shown;
            let more = if shown < files.len() { format!(", … {} more", files.len() - shown) } else { String::new() };
            let dir = if dir.is_empty() { "(root)" } else { dir };
            out.push_str(&format!("- {dir} {}{more}\n", files[..shown].join(", ")));
        }
    }
    out.push_str("\n## Files, most important first\n\n");
    out
}

fn tail(omitted: &[Omission], names: usize) -> String {
    let mut by_reason: BTreeMap<OmitReason, Vec<&str>> = BTreeMap::new();
    for o in omitted.iter().filter(|o| o.reason != OmitReason::Empty) {
        by_reason.entry(o.reason).or_default().push(&o.path);
    }
    if by_reason.is_empty() {
        return String::new();
    }
    let per_reason = names.min(25);
    let mut out = String::from("## Left out\n\n");
    for (reason, mut paths) in by_reason {
        // Budget omissions stay in order of importance; the rest read better sorted.
        if reason != OmitReason::Budget {
            paths.sort_unstable();
        }
        // Media and generated files are noise; a few examples are enough.
        let limit =
            if matches!(reason, OmitReason::Binary | OmitReason::Generated) { per_reason.min(5) } else { per_reason };
        out.push_str(&format!("- {} ({})", reason.label(), paths.len()));
        if limit > 0 {
            out.push_str(&format!(": {}", paths[..paths.len().min(limit)].join(", ")));
            if paths.len() > limit {
                out.push_str(&format!(", … {} more", paths.len() - limit));
            }
        }
        out.push('\n');
    }
    out
}
