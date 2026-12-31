//! Turns a repository into one Markdown file that a language model can read.
//!
//! `ingest` finds readable files, `discover` and `graph` rank them, `compress` offers each file
//! at four levels of detail, `plan` picks levels that fit the token budget, `render` writes the result.

pub mod compress;
pub mod discover;
pub mod focus;
pub mod graph;
pub mod ingest;
pub mod plan;
pub mod render;
pub mod secrets;
pub mod syntax;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// Below this there is no room for a useful overview plus any code.
pub const MIN_TOKENS: usize = 1_000;
pub const DEFAULT_TOKENS: usize = 50_000;

/// How much detail a file starts with. A tight budget can lower it further, never raise it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    Light = 1,
    #[default]
    Medium = 2,
    Aggressive = 3,
    Ultra = 4,
}

impl Preset {
    pub const ALL: [Preset; 4] = [Preset::Light, Preset::Medium, Preset::Aggressive, Preset::Ultra];

    pub fn from_level(level: u8) -> Option<Preset> {
        Preset::ALL.into_iter().find(|p| p.level() == level)
    }

    pub fn from_name(name: &str) -> Option<Preset> {
        Preset::ALL.into_iter().find(|p| p.name() == name)
    }

    pub fn level(self) -> u8 {
        self as u8
    }

    pub fn name(self) -> &'static str {
        match self {
            Preset::Light => "light",
            Preset::Medium => "medium",
            Preset::Aggressive => "aggressive",
            Preset::Ultra => "ultra",
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            Preset::Light => "all code in full, only large data files shortened",
            Preset::Medium => "short functions in full, long bodies folded",
            Preset::Aggressive => "signatures, types and doc comments",
            Preset::Ultra => "outline: one line per symbol, with line numbers",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    /// Folder, Git URL, or GitHub `owner/repo`.
    pub source: Option<String>,
    /// Hard limit for the whole output, headings included.
    pub target_tokens: Option<usize>,
    /// 1: light, 2: medium, 3: aggressive, 4: ultra. `None` decides per file, as detailed as fits.
    pub preset: Option<u8>,
    pub output_path: Option<PathBuf>,
    pub include_tests: bool,
    /// What the reader is going to work on, e.g. "login session". Matching files stay in full.
    pub focus: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            source: Some(".".to_string()),
            target_tokens: Some(DEFAULT_TOKENS),
            preset: None,
            output_path: Some(PathBuf::from("repo.md")),
            include_tests: false,
            focus: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OmitReason {
    Budget,
    Test,
    Sensitive,
    Generated,
    TooLarge,
    License,
    OwnOutput,
    Unreadable,
    Binary,
    Empty,
}

impl OmitReason {
    pub fn label(self) -> &'static str {
        match self {
            OmitReason::Budget => "did not fit the token budget",
            OmitReason::Test => "tests",
            OmitReason::Sensitive => "may hold credentials",
            OmitReason::Generated => "generated or vendored",
            OmitReason::TooLarge => "larger than 1 MB",
            OmitReason::License => "license text",
            OmitReason::OwnOutput => "earlier repomd output",
            OmitReason::Unreadable => "could not be read",
            OmitReason::Binary => "binary or media",
            OmitReason::Empty => "empty",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Omission {
    pub path: String,
    pub reason: OmitReason,
}

#[derive(Debug, Clone)]
pub struct GenerateResult {
    pub markdown: String,
    pub stats: GenerationStats,
}

#[derive(Debug, Clone, Serialize)]
pub struct GenerationStats {
    pub project: String,
    pub files_scanned: usize,
    pub files_included: usize,
    pub files_omitted: usize,
    /// Tokens (cl100k_base) in the complete output.
    pub total_tokens: usize,
    /// Tokens in the original text of the included files.
    pub source_tokens: usize,
    pub token_budget: usize,
    /// Budget needed for every file to appear at the chosen preset. Equal to `total_tokens` when it already does.
    pub tokens_for_full_preset: usize,
    pub preset_name: String,
    pub preset_level: u8,
    /// No preset was asked for. `preset_name` is then "light" if every file fits complete, else "auto".
    pub automatic_preset: bool,
    pub processing_time_ms: u64,
    pub output_bytes: usize,
    pub secrets_removed: usize,
    pub focus_files: Vec<String>,
    pub file_details: Vec<FileDetail>,
    pub omitted: Vec<Omission>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileDetail {
    pub path: String,
    pub role: String,
    pub score: f32,
    pub used_by: usize,
    /// "full", "folded", "signatures", "outline", ...
    pub detail: String,
    pub compression_level: u8,
    pub source_tokens: usize,
    pub tokens: usize,
}

pub struct SourceContext {
    pub path: PathBuf,
    pub name: String,
    _temp_dir: Option<tempfile::TempDir>,
}

/// `owner/repo`, unless a folder with that name exists.
fn github_shorthand(source: &str) -> Option<String> {
    let (owner, repo) = source.split_once('/')?;
    let valid = |s: &str| {
        !s.is_empty() && !s.starts_with(['.', '-']) && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    (valid(owner) && valid(repo) && !Path::new(source).exists()).then(|| format!("https://github.com/{owner}/{repo}"))
}

pub fn is_remote(source: &str) -> bool {
    ["https://", "http://", "git@"].iter().any(|p| source.starts_with(p))
}

/// Opens a folder, or clones a remote repository into a temporary one.
pub fn resolve_source(source: &str) -> anyhow::Result<SourceContext> {
    let source = source.trim();
    let local = Path::new(source);
    if !is_remote(source) && local.exists() {
        let name = local.canonicalize().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
        return Ok(SourceContext {
            path: local.to_path_buf(),
            name: name.unwrap_or_else(|| "repository".into()),
            _temp_dir: None,
        });
    }
    let url = match github_shorthand(source) {
        Some(url) => url,
        None if is_remote(source) => source.to_string(),
        None => anyhow::bail!("Source not found: {source}\nUse a folder, a Git URL, or a GitHub name like owner/repo."),
    };

    let dir = tempfile::tempdir()?;
    let output = Command::new("git")
        .args(["-c", "core.longpaths=true", "clone", "--depth", "1", "--quiet", "--", &url])
        .arg(dir.path())
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| anyhow::anyhow!("Could not run git, which is needed for remote repositories: {e}"))?;
    if !output.status.success() {
        anyhow::bail!("Could not clone {url}\n{}", String::from_utf8_lossy(&output.stderr).trim());
    }
    let name = url.trim_end_matches('/').trim_end_matches(".git").rsplit(['/', ':']).next().unwrap_or("repository");
    Ok(SourceContext { path: dir.path().to_path_buf(), name: name.to_string(), _temp_dir: Some(dir) })
}

pub fn count_tokens(text: &str) -> usize {
    static BPE: OnceLock<tiktoken_rs::CoreBPE> = OnceLock::new();
    BPE.get_or_init(|| tiktoken_rs::cl100k_base().expect("bundled tokenizer data"))
        .encode_with_special_tokens(text)
        .len()
}

pub fn generate(config: Config) -> anyhow::Result<String> {
    Ok(generate_with_stats(config)?.markdown)
}

pub fn generate_with_stats(config: Config) -> anyhow::Result<GenerateResult> {
    let start = std::time::Instant::now();
    let preset = match config.preset {
        None => None,
        Some(level) => {
            Some(Preset::from_level(level).ok_or_else(|| anyhow::anyhow!("Unknown preset level {level}, use 1 to 4"))?)
        }
    };
    let budget = config.target_tokens.unwrap_or(DEFAULT_TOKENS);
    if budget < MIN_TOKENS {
        anyhow::bail!("A budget of {budget} tokens is too small, use at least {MIN_TOKENS}");
    }

    let source = resolve_source(config.source.as_deref().unwrap_or("."))?;
    let mut scan = ingest::scan(&source.path)?;
    if let Some(out) = &config.output_path {
        let out = out.to_string_lossy().replace('\\', "/");
        let out = out.trim_start_matches("./");
        plan::omit_where(&mut scan, OmitReason::OwnOutput, |f| f.path == out);
    }
    plan::omit_where(&mut scan, OmitReason::License, |f| {
        let stem = discover::file_name(&f.path).split('.').next().unwrap_or("").to_uppercase();
        matches!(stem.as_str(), "LICENSE" | "LICENCE" | "COPYING" | "UNLICENSE") || stem.starts_with("LICENSE-")
    });
    if !config.include_tests {
        plan::omit_where(&mut scan, OmitReason::Test, |f| f.role == discover::FileRole::Test);
    }
    if scan.files.is_empty() {
        anyhow::bail!("No readable source files found in {}", config.source.as_deref().unwrap_or("."));
    }

    let query = config.focus.as_deref().map(str::trim).filter(|q| !q.is_empty());
    if let Some(query) = query {
        focus::apply(&mut scan, query)?;
    }

    let options = plan::Options {
        project: source.name.clone(),
        preset,
        budget,
        include_tests: config.include_tests,
        focus: query.map(String::from),
    };
    let planned = plan::build(scan, &options)?;
    let mut stats = planned.stats;
    stats.processing_time_ms = start.elapsed().as_millis() as u64;
    Ok(GenerateResult { markdown: planned.markdown, stats })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_names_expand_but_paths_do_not() {
        assert_eq!(github_shorthand("Ardelyo/repomd").as_deref(), Some("https://github.com/Ardelyo/repomd"));
        for path in ["./src", "../x/y", "a/b/c", "src/ingest.rs", "C:/x"] {
            assert_eq!(github_shorthand(path), None, "{path}");
        }
    }
}
