<!-- repomd:output -->
# repomd

This is the repomd repository in one file, made by repomd. The most important files are the most complete, the others are shortened.
`… 42 lines` marks code that was left out; `calls x` names functions of this repository used there. Ask for the original file when you need the hidden part.

## Overview

- Languages: Rust 83%, CSS 6%, Python 5%, TypeScript 5%
- Main dependencies: axum, repomd-core, serde, serde_json, tokio, tower-http, tracing, tracing-subscriber, uuid, anyhow, arboard, clap, console, dialoguer, indicatif
- Entry points: cli/src/main.rs, api/src/main.rs, core/src/lib.rs, web/src/app/layout.tsx
- Most imported (by how many files): core/src/discover.rs (8), core/src/ingest.rs (3), core/src/render.rs (3), core/src/syntax.rs (3), core/src/compress.rs (2), core/src/plan.rs (2)
- Files: 39 shown, 8 left out (listed at the end)
- Size: about 17k tokens, from 52k in the original files

## Structure

- (root) .gitignore, Cargo.toml, README.md, rustfmt.toml
- .github/workflows/ ci.yml
- api/ Cargo.toml, Dockerfile
- api/src/ main.rs
- benchmarks/ RESULTS.md, results.json, run.py
- cli/ Cargo.toml
- cli/src/ main.rs
- core/ Cargo.toml
- core/src/ compress.rs, discover.rs, focus.rs, graph.rs, ingest.rs, lib.rs, plan.rs, render.rs, secrets.rs, syntax.rs
- extensions/github-action/ action.yml
- web/ .eslintrc.json, .gitignore, Dockerfile, README.md, next.config.mjs, package.json, postcss.config.mjs, tailwind.config.ts, tsconfig.json
- web/src/app/ globals.css, layout.tsx, page.tsx
- web/src/app/api/version/ route.ts
- web/src/components/ UpdateManager.tsx

## Files, most important first

### README.md
docs · headings and first paragraphs
````markdown
[Tentang · About](#tentang--about) &nbsp;·&nbsp;
[Mulai Cepat · Quick Start](#mulai-cepat--quick-start) &nbsp;·&nbsp;
[Penggunaan · Usage](#penggunaan--usage) &nbsp;·&nbsp;
[Cara Kerja · How It Works](#cara-kerja--how-it-works) &nbsp;·&nbsp;
[Benchmark](#benchmark) &nbsp;·&nbsp;
[Berkontribusi · Contribute](./CONTRIBUTING.md)

## Tentang · About

`repomd` mengubah seluruh isi repositori — baik lokal maupun remote — menjadi satu file Markdown yang dioptimalkan untuk token. Alat ini menilai kepentingan setiap file, mengompres konten secara semantik sesuai dengan tekanan token yang tersedia, lalu mengemas hasilnya menjadi konteks repositori yang siap ditempel ke antarmuka model bahasa besar mana pun.

## Fitur Utama · Key Features

- **Penilaian File Cerdas** — File diurutkan dari perannya, berapa banyak file lain yang meng-import-nya, dan seberapa padat logikanya.
- **Mode Fokus** — `--focus "login session"` menampilkan file yang cocok secara utuh, sisanya cukup signature.
- **Aman Ditempel** — `.env`, file kunci, dan token yang formatnya dikenali tidak ikut masuk ke output.
- **Kompresi Semantik** — Bukan pemotongan acak. Isi fungsi yang panjang dilipat menjadi catatan seperti `{ … 42 lines; calls loadUser }`, sedangkan signature-nya tetap ada. Memakai tree-sitter untuk Rust, Python, JavaScript, TypeScript, Go, Java, PHP, Ruby, C, dan C++.
- **Lokal & Remote** — Bekerja langsung pada direktori lokal maupun URL GitHub, tanpa perlu clone manual.
- **Empat Level Preset** — Dari `light` hingga `ultra`. Tanpa `-p`, detail dipilih per file: file terpenting paling lengkap, sisanya diringkas supaya muat.
- **Anggaran Token Pasti** — Batas `-t` berlaku untuk seluruh output dan dicek pada hasil akhirnya. Kalau tidak muat, file yang kurang penting diringkas lebih dulu.
- **Siap CI/CD** — Output format JSON tersedia untuk integrasi dengan pipeline otomatis.

## Mulai Cepat · Quick Start

**Prasyarat · Requirement:** Pastikan Rust sudah terpasang. Dapatkan di [rustup.rs](https://rustup.rs).

(… 7 lines of code)

## Penggunaan · Usage

### Wizard Interaktif · Interactive Wizard

Cara termudah untuk memulai. Jalankan `repomd` tanpa argumen untuk membuka wizard yang memandu seluruh proses konfigurasi secara bertahap.

```bash
repomd
```

### Buat dari Direktori Lokal · Generate from Local Directory

Menghasilkan `repo.md` dari direktori aktif dengan batas 50 ribu token.

```bash
repomd .
```

```bash
repomd . --focus "login session"
```

### Buat dari URL GitHub · Generate from a GitHub URL

Tidak perlu clone manual. Tempel URL langsung — `repomd` akan melakukan clone sementara ke direktori temporer, mengekstrak konteks, lalu membersihkan hasilnya secara otomatis.

```bash
repomd pallets/flask -p ultra
repomd https://github.com/pallets/flask -t 100k
```

### Salin Langsung ke Clipboard · Copy to Clipboard

Lewati pembuatan file dan salin hasil langsung ke clipboard sistem.

```bash
repomd . --copy
```

### Inspeksi Prioritas File · Inspect File Scoring

Lihat bagaimana `repomd` menilai dan mengurutkan file sebelum proses dimulai.

```bash
repomd inspect
```

## Parameter · Flags

| Flag | Keterangan · Description |
|:---|:---|
| `-t, --tokens <NUM>` | Batas token seluruh output, misalnya `30000` atau `128k` (default: `50k`) |
| `-p, --preset <STR>` | `light` · `medium` · `aggressive` · `ultra` (default: dipilih per file, sedetail yang muat) |
| `-f, --focus <KATA>` | Yang sedang dikerjakan; file yang cocok tampil utuh dan paling atas |
| `-o, --output <FILE>` | File tujuan, atau `-` untuk standard output (default: `repo.md`) |
| `--include-tests` | Ikutkan file tes (default: tidak ikut) |
| `--dry-run` | Pratinjau hasil tanpa menulis file apapun ke disk |
| `--copy` | Salin hasil langsung ke clipboard |
| `-v, --verbose` | Tampilkan statistik kompresi tiap file di dashboard |
| `-q, --quiet` | Sembunyikan spinner dan output dashboard |
| `--json` | Keluarkan statistik generasi dalam format JSON untuk CI/CD |

## Cara Kerja · How It Works

`repomd` memproses repositori melalui empat tahap pipeline secara berurutan:

(… 24 lines of code)

### Level Kompresi · Compression Levels

| Preset | Lebih kecil (median) | Yang Dipertahankan · What Is Kept |
|:---|:---:|:---|
| `light` | 1,0× | Semua kode utuh, hanya file data besar yang dipendekkan |
| `medium` | 1,4× | Fungsi pendek utuh, isi fungsi panjang dilipat |
| `aggressive` | 2,7× | Signature, tipe, dan komentar dokumentasi |
| `ultra` | 8,2× | Kerangka: satu baris per simbol, dengan nomor baris |

## Benchmark

Angka di atas adalah median dari delapan repositori publik, diukur dengan menjalankan binary `repomd` dan menghitung token di file yang benar-benar ditulisnya. Tabel per repositori dan metodenya ada di [`benchmarks/RESULTS.md`](./benchmarks/RESULTS.md); skripnya di [`benchmarks/run.py`](./benchmarks/run.py).

## Kontribusi · Contributing

Kontribusi, laporan masalah, dan permintaan fitur sangat disambut baik. Silakan buka [issue](https://github.com/ardelyo/repomd/issues) atau ajukan pull request. Pastikan setiap perubahan disertai pengujian yang relevan.

## Lisensi · License

Didistribusikan di bawah Lisensi MIT. Lihat [`LICENSE`](./LICENSE) untuk informasi lebih lanjut.
````

### core/src/discover.rs
code · long bodies folded · used by 8 files
```rust
//! What a file is (its role and language) and how much it matters.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileRole {
    CoreLogic,
    EntryPoint,
    Interface,
    Schema,
    Config,
    Test,
    Documentation,
    DataFile,
    StyleSheet,
    Generated,
}

impl FileRole {
    fn weight(self) -> f32 {
        match self {
            FileRole::EntryPoint => 0.95,
            FileRole::CoreLogic | FileRole::Interface | FileRole::Schema => 0.80,
            FileRole::Config => 0.45,
            FileRole::Documentation => 0.40,
            FileRole::Test => 0.30,
            FileRole::DataFile => 0.20,
            FileRole::StyleSheet => 0.10,
            FileRole::Generated => 0.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FileRole::CoreLogic => "code",
            FileRole::EntryPoint => "entry point",
            FileRole::Interface => "types",
            FileRole::Schema => "schema",
            FileRole::Config => "config",
            FileRole::Test => "test",
            FileRole::Documentation => "docs",
            FileRole::DataFile => "data",
            FileRole::StyleSheet => "styles",
            FileRole::Generated => "generated",
        }
    }
}

/// A readable file. `path` is relative to the repository root and always uses `/`.
#[derive(Debug, Clone)]
pub struct ScoredFile {
    pub path: String,
    pub content: String,
    pub role: FileRole,
    /// 0.0 to 1.0, higher is more important.
    pub score: f32,
    /// How many files in the repository import this one.
    pub used_by: usize,
    /// Matches the `focus` query, so it is kept in full.
    pub focused: bool,
    pub redacted: usize,
}

pub fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn extension(path: &str) -> String {
    Path::new(file_name(path)).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Images, archives, fonts and other formats that are never useful as text.
pub fn is_asset(path: &str) -> bool { … 54 lines }

/// Generated by path alone, so the file does not even have to be read.
pub fn is_generated_path(path: &str) -> bool { … 27 lines }

fn is_generated_content(ext: &str, content: &str) -> bool {
    let head: String = content.lines().take(5).collect::<Vec<_>>().join("\n");
    if head.contains("@generated") || head.contains("Code generated by") {
        return true;
    }
    if ext == "json" && content.starts_with("{\"reason\":\"compiler-") {
        return true;
    }
    // Minified bundles: a few enormous lines.
    matches!(ext, "js" | "mjs" | "css") && content.len() > 5_000 && content.len() / content.lines().count().max(1) > 500
}

/// Matches whole words only: `latest.ts` and `inspector.ts` are not tests.
fn is_test(path: &str) -> bool { … 18 lines; calls file_name }

pub fn classify_role(path: &str, content: &str) -> FileRole { … 36 lines; calls extension, file_name, is_generated_path, is_generated_content, is_test }

/// Importance from what the file is, how many files use it, and how much logic it holds.
/// `usage` is the share of the most-imported file's import count (0.0 to 1.0).
pub fn score(path: &str, content: &str, role: FileRole, usage: f32) -> f32 { … 30 lines; calls file_name, weight, logic_density }

/// Share of lines that branch or define something; 20% or more counts as dense.
fn logic_density(content: &str) -> f32 { … 25 lines }

/// Display name and Markdown fence tag.
pub fn language(path: &str) -> Option<(&'static str, &'static str)> { … 38 lines; calls file_name, extension }

#[cfg(test)]
mod tests { … 36 lines of tests }
```

### cli/src/main.rs
entry point · long bodies folded
```rust
use clap::{Args, Parser, Subcommand, ValueEnum};
use console::{style, StyledObject, Term};
use dialoguer::{theme::ColorfulTheme, Input, Select};
use indicatif::{ProgressBar, ProgressStyle};
use repomd_core::{generate_with_stats, Config, GenerationStats, OmitReason, Preset, DEFAULT_TOKENS, MIN_TOKENS};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::time::Duration;

const EXAMPLES: &str = "\
Examples:
  repomd                              Ask a few questions, then write repo.md
  repomd .                            This folder, as much detail as fits 50k tokens
  repomd owner/repo                   A GitHub repository, no clone needed
  repomd . --focus \"login session\"    Full code for what matches, signatures for the rest
  repomd . -p ultra --copy            Smallest form, straight to the clipboard
  repomd . -t 128k -o - | less        Print to the terminal instead of a file
  repomd inspect .                    See how files are ranked before generating";

#[derive(Parser)]
#[command(
    name = "repomd",
    version,
    about = "Turn a repository into one Markdown file that an AI model can read.",
    after_help = EXAMPLES,
    args_conflicts_with_subcommands = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[command(flatten)]
    generate: GenerateArgs,
}

#[derive(Subcommand)]
enum Commands {
    /// Write the context file (same as `repomd <SOURCE>`)
    Generate(GenerateArgs),
    /// Show how files are ranked and what would be left out, without writing anything
    Inspect(InspectArgs),
    /// Explain the presets and show the defaults
    Config,
    /// Show how to update repomd
    Update,
}

#[derive(Args)]
struct GenerateArgs {
    /// Folder, Git URL, or GitHub name such as owner/repo
    #[arg(default_value = ".")]
    source: String,

    /// Output file, or - for standard output [default: repo.md, or nothing with --copy]
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Token limit for the whole output, e.g. 30000 or 128k
    #[arg(short, long, value_parser = parse_tokens, default_value = "50k")]
    tokens: usize,

    /// How much detail to keep [default: decided per file, as much as fits]
    #[arg(short, long)]
    preset: Option<PresetArg>,

    /// What you will work on; matching files stay in full and come first
    #[arg(short, long, value_name = "WORDS")]
    focus: Option<String>,

    /// Include test files
    #[arg(long)]
    include_tests: bool,

    /// Copy the result to the clipboard
    #[arg(short, long)]
    copy: bool,

    /// Print nothing except errors
    #[arg(short, long)]
    quiet: bool,

    /// List every file with its detail level and token count
    #[arg(short, long)]
    verbose: bool,

    /// Print the statistics as JSON
    #[arg(long)]
    json: bool,

    /// Report what would happen without writing or copying
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
struct InspectArgs {
    /// Folder, Git URL, or GitHub name such as owner/repo
    #[arg(default_value = ".")]
    source: String,

    /// Show every file instead of the first 40
    #[arg(short, long)]
    all: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum PresetArg {
    /// All code in full, only large data files shortened
    Light,
    /// Short functions in full, long bodies folded
    Medium,
    /// Signatures, types and doc comments
    Aggressive,
    /// Outline: one line per symbol, with line numbers
    Ultra,
}

impl From<PresetArg> for Preset {
    fn from(p: PresetArg) -> Preset {
        match p {
            PresetArg::Light => Preset::Light,
            PresetArg::Medium => Preset::Medium,
            PresetArg::Aggressive => Preset::Aggressive,
            PresetArg::Ultra => Preset::Ultra,
        }
    }
}

fn parse_tokens(text: &str) -> Result<usize, String> {
    let clean = text.trim().to_lowercase().replace([',', '_'], "");
    let (digits, factor) = match clean.strip_suffix('k') {
        Some(digits) => (digits, 1_000),
        None => (clean.as_str(), 1),
    };
    let tokens = digits.parse::<usize>().map_err(|_| "use a number such as 30000 or 128k".to_string())? * factor;
    if tokens < MIN_TOKENS {
        return Err(format!("too small, the minimum is {MIN_TOKENS}"));
    }
    Ok(tokens)
}

// ─── Terminal output ────────────────────────────────────────────────────────
// Everything for people goes to stderr, so stdout only ever holds the result.

fn s<D>(value: D) -> StyledObject<D> {
    style(value).for_stderr()
}

fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn plural(n: usize, word: &str) -> String {
    format!("{} {word}{}", grouped(n), if n == 1 { "" } else { "s" })
}

fn bar(percent: usize) -> String {
    let filled = (percent.min(100) + 5) / 10;
    format!("{}{}", "█".repeat(filled), "░".repeat(10 - filled))
}

fn spinner(message: String) -> ProgressBar {
    let sp = ProgressBar::new_spinner();
    sp.set_style(ProgressStyle::with_template("  {spinner:.cyan} {msg}").expect("valid template"));
    sp.set_message(message);
    sp.enable_steady_tick(Duration::from_millis(80));
    sp
}

fn print_summary(stats: &GenerationStats, destination: &str) { … 67 lines; calls from_name }

fn print_files(stats: &GenerationStats) {
    eprintln!("\n  {:>7}  {:>5}  {:<11} {:<24} FILE", "TOKENS", "USED", "ROLE", "DETAIL");
    for f in &stats.file_details {
        let detail = f.detail.split(',').next().unwrap_or("");
        let used = if f.used_by > 0 { f.used_by.to_string() } else { "-".into() };
        eprintln!("  {:>7}  {:>5}  {:<11} {:<24} {}", grouped(f.tokens), used, f.role, detail, f.path);
    }
    for o in &stats.omitted {
        eprintln!(
            "  {}",
            s(format!("{:>7}  {:>5}  {:<11} {:<24} {}", "-", "-", "left out", o.reason.label(), o.path)).dim()
        );
    }
}

// ─── Commands ───────────────────────────────────────────────────────────────

fn wizard() -> anyhow::Result<GenerateArgs> { … 44 lines; calls default, from }

fn generate(args: GenerateArgs) -> anyhow::Result<()> { … 70 lines; calls from, spinner, generate_with_stats, level, print_files, print_summary }

fn inspect(args: InspectArgs) -> anyhow::Result<()> { … 24 lines; calls spinner, resolve_source, scan }

fn show_config() {
    println!("Defaults\n  tokens   {}\n  output   repo.md\n  tests    left out\n  preset   decided per file, as much detail as fits\n", grouped(DEFAULT_TOKENS));
    println!("Presets");
    for p in Preset::ALL {
        println!("  {:<11} {}", p.name(), p.describe());
    }
}

fn show_update() {
    println!("You have repomd {}.\n", env!("CARGO_PKG_VERSION"));
    println!("To install the newest version from GitHub:");
    println!("  cargo install --git https://github.com/Ardelyo/repomd repomd --force");
}

fn main() { … 20 lines; calls generate, inspect, show_config, show_update, wizard }
```

### api/src/main.rs
entry point · long bodies folded
```rust
use axum::{
    extract::Json,
    http::StatusCode,
    routing::{get, post},
    Router,
};
use repomd_core::{generate_with_stats, is_remote, Config, GenerationStats, Preset, DEFAULT_TOKENS};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[derive(Deserialize)]
struct GenerateRequest {
    source: String,
    preset: Option<String>,
    max_tokens: Option<usize>,
    #[serde(default)]
    options: GenerateOptions,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct GenerateOptions {
    include_tests: bool,
    focus: Option<String>,
}

#[derive(Serialize)]
struct GenerateResponse {
    id: String,
    output: String,
    stats: ResponseStats,
}

#[derive(Serialize)]
struct ResponseStats {
    output_tokens: usize,
    #[serde(flatten)]
    details: GenerationStats,
}

type ApiError = (StatusCode, Json<serde_json::Value>);

fn error(status: StatusCode, message: impl ToString) -> ApiError {
    (status, Json(serde_json::json!({ "error": message.to_string() })))
}

/// Anyone who can reach the port could otherwise read any folder on this machine.
fn local_paths_allowed() -> bool {
    std::env::var("REPOMD_API_ALLOW_LOCAL").is_ok_and(|v| v == "1")
}

fn to_config(request: GenerateRequest, allow_local: bool) -> Result<Config, ApiError> { … 22 lines; calls is_remote, error, level, from_name }

async fn generate_context(Json(request): Json<GenerateRequest>) -> Result<Json<GenerateResponse>, ApiError> {
    let config = to_config(request, local_paths_allowed())?;
    // Cloning and parsing block, so they must not run on the async workers.
    let result = tokio::task::spawn_blocking(move || generate_with_stats(config))
        .await
        .map_err(|e| error(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .map_err(|e| error(StatusCode::UNPROCESSABLE_ENTITY, e))?;
    Ok(Json(GenerateResponse {
        id: format!("rmd_{}", uuid::Uuid::new_v4().simple()),
        output: result.markdown,
        stats: ResponseStats { output_tokens: result.stats.total_tokens, details: result.stats },
    }))
}

async fn health_check() -> &'static str {
    "repomd API is operational"
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/generate", post(generate_context))
        .route("/health", get(health_check))
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("repomd API listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests { … 24 lines of tests }
```

### core/src/lib.rs
entry point · long bodies folded
```rust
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
pub fn resolve_source(source: &str) -> anyhow::Result<SourceContext> { … 29 lines; calls is_remote, file_name, github_shorthand }

pub fn count_tokens(text: &str) -> usize {
    static BPE: OnceLock<tiktoken_rs::CoreBPE> = OnceLock::new();
    BPE.get_or_init(|| tiktoken_rs::cl100k_base().expect("bundled tokenizer data"))
        .encode_with_special_tokens(text)
        .len()
}

pub fn generate(config: Config) -> anyhow::Result<String> {
    Ok(generate_with_stats(config)?.markdown)
}

pub fn generate_with_stats(config: Config) -> anyhow::Result<GenerateResult> { … 46 lines; calls from_level, resolve_source, scan, omit_where, file_name }

#[cfg(test)]
mod tests { … 9 lines of tests }
```

### core/src/syntax.rs
code · long bodies folded · used by 3 files
```rust
//! Syntax-aware folding and outlining, built on tree-sitter.
//!
//! Folding replaces the inside of long functions with a note such as
//! `{ … 42 lines; calls loadUser, hashPassword }`. Outlining keeps one line per symbol.

use std::collections::HashSet;
use tree_sitter::{Language, Node, Parser, Tree};

/// Guards against stack overflow on pathological input such as `1+1+1+…`.
const MAX_DEPTH: usize = 180;
const MAX_SIGNATURE: usize = 200;

/// Method names of standard libraries. A repository function with such a name cannot be told apart from them.
const GENERIC_CALLS: &[&str] = &[
    "append", "apply", "build", "call", "clear", "clone", "close", "contains", "copy", "count", "create", "delete",
    "filter", "find", "flush", "format", "insert", "join", "next", "open", "parse", "push", "read", "remove",
    "replace", "reset", "send", "split", "start", "stop", "test", "update", "write",
];

pub struct FoldOptions<'a> {
    pub max_body_lines: usize,
    pub max_literal_lines: usize,
    /// Drop comments that are not documentation, and shorten long documentation.
    pub trim_comments: bool,
    /// Replace the import block with one line of module names.
    pub squash_imports: bool,
    /// Keep in-file test modules (`#[cfg(test)]`).
    pub keep_tests: bool,
    /// Names defined in this repository; only calls to these are worth mentioning.
    pub known: &'a HashSet<String>,
}

fn grammar(ext: &str) -> Option<Language> { … 14 lines }

/// Languages that can call each other's functions.
pub fn family(ext: &str) -> &'static str { … 13 lines }

fn parse(content: &str, ext: &str) -> Option<Tree> {
    let mut parser = Parser::new();
    parser.set_language(&grammar(ext)?).ok()?;
    parser.parse(content, None)
}

fn hash_comments(ext: &str) -> bool {
    matches!(ext, "py" | "pyi" | "rb")
}

fn is_function(node: &Node) -> bool { … 22 lines }

fn is_anonymous(node: &Node) -> bool {
    matches!(
        node.kind(),
        "function_expression"
            | "arrow_function"
            | "func_literal"
            | "closure_expression"
            | "lambda_expression"
            | "anonymous_function"
    )
}

fn is_type(node: &Node) -> bool { … 28 lines; calls parent }

fn is_comment(node: &Node) -> bool {
    matches!(node.kind(), "comment" | "line_comment" | "block_comment")
}

fn text<'a>(node: &Node, src: &'a str) -> &'a str {
    src.get(node.start_byte()..node.end_byte()).unwrap_or("")
}

fn children<'a>(node: &Node<'a>) -> Vec<Node<'a>> {
    let mut cursor = node.walk();
    node.children(&mut cursor).collect()
}

fn line_count(s: &str) -> usize {
    s.lines().count().max(1)
}

/// Lines of code inside a body, not counting the lines that only hold its braces.
fn inner_lines(body: &str) -> usize {
    let n = line_count(body);
    if body.starts_with('{') && n > 2 {
        n - 2
    } else {
        n
    }
}

/// `describe('…', () => { … })` and friends only group other tests.
fn is_suite_call(node: &Node, src: &str) -> bool {
    node.kind() == "call_expression"
        && node
            .child_by_field_name("function")
            .is_some_and(|f| matches!(text(&f, src).split('.').next_back(), Some("describe" | "context" | "suite")))
}

fn function_argument<'a>(call: &Node<'a>) -> Option<Node<'a>> {
    let args = call.child_by_field_name("arguments")?;
    children(&args).into_iter().find(is_function)
}

/// A callback or immediately-invoked function that wraps most of the file.
fn is_file_wrapper(node: &Node, src: &str) -> bool {
    is_anonymous(node)
        && (node.end_byte() - node.start_byte()) * 2 > src.len()
        && node.parent().is_some_and(|p| {
            matches!(p.kind(), "arguments" | "parenthesized_expression" | "call_expression" | "unary_expression")
        })
}

fn is_test_module(node: &Node, src: &str) -> bool {
    let mut previous = node.prev_named_sibling();
    while let Some(p) = previous.filter(|p| p.kind() == "attribute_item") {
        if text(&p, src).contains("cfg(test)") {
            return true;
        }
        previous = p.prev_named_sibling();
    }
    false
}

fn contains_function(node: &Node, depth: usize) -> bool {
    depth < MAX_DEPTH && children(node).iter().any(|c| is_function(c) || contains_function(c, depth + 1))
}

// ─── Folding ────────────────────────────────────────────────────────────────

struct Folder<'a> {
    src: &'a str,
    ext: &'a str,
    opts: &'a FoldOptions<'a>,
    edits: Vec<(usize, usize, String)>,
}

pub fn fold(content: &str, ext: &str, opts: &FoldOptions) -> Option<String> { … 22 lines; calls squash_imports, visit }

impl<'a> Folder<'a> {
    fn replace(&mut self, start: usize, end: usize, with: String) {
        if with.len() < end - start {
            self.edits.push((start, end, with));
        }
    }

    fn visit(&mut self, node: &Node, depth: usize) { … 29 lines; calls is_comment, comment, is_function, is_file_wrapper, visit_children, body }

    fn visit_children(&mut self, node: &Node, depth: usize) {
        for child in children(node) {
            self.visit(&child, depth + 1);
        }
    }

    fn body(&mut self, body: &Node) { … 22 lines; calls text, docstring, inner_lines, shorten_doc, calls }

    /// Repository functions called from a body that is about to be hidden.
    fn calls(&self, body: &Node) -> Vec<String> { … 34 lines; calls text, children, walk }

    fn literal(&mut self, node: &Node) -> bool { … 50 lines; calls text, line_count, parent, shorten_doc, contains_function }

    fn comment(&mut self, node: &Node) { … 34 lines; calls text, line_count, hash_comments, is_comment }

    fn squash_imports(&mut self, root: &Node) { … 33 lines; calls children, text, import_names, hash_comments }
}

fn import_names(raw: &str, kind: &str, ext: &str) -> Vec<String> { … 19 lines }

fn docstring<'a>(body: &Node, src: &'a str) -> Option<&'a str> {
    let first = body.named_child(0)?;
    let string = if first.kind() == "expression_statement" { first.named_child(0)? } else { first };
    (string.kind() == "string" && string.start_byte() == body.start_byte()).then(|| text(&string, src))
}

/// First paragraph of a docstring, at most four lines.
fn shorten_doc(doc: &str) -> String { … 16 lines; calls line_count }

// ─── Outline ────────────────────────────────────────────────────────────────

struct Outline<'a> {
    src: &'a str,
    first_line: usize,
    out: Vec<String>,
}

/// One line per function, type and route: `12: export async function loadUser(id: string)`.
/// `first_line` is the line number of the start of `content` in its file.
pub fn outline(content: &str, ext: &str, first_line: usize) -> Option<Vec<String>> {
    let tree = parse(content, ext)?;
    let mut o = Outline { src: content, first_line, out: Vec::new() };
    o.visit(&tree.root_node(), 0, 0);
    (!o.out.is_empty()).then_some(o.out)
}

impl Outline<'_> {
    fn emit(&mut self, start: &Node, end_byte: usize, indent: usize, prefix: &str) {
        let raw = self.src.get(start.start_byte()..end_byte).unwrap_or("");
        let flat = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let flat = flat.trim_end_matches(['{', ' ', ',', '(', ':', '=']).trim_end_matches("=>").trim_end();
        if flat.is_empty() {
            return;
        }
        let mut line: String = flat.chars().take(MAX_SIGNATURE).collect();
        if flat.chars().count() > MAX_SIGNATURE {
            line.push('…');
        }
        let number = start.start_position().row + self.first_line;
        self.out.push(format!("{number}: {}{prefix}{line}", "  ".repeat(indent)));
    }

    fn visit_children(&mut self, node: &Node, indent: usize, depth: usize) {
        for child in children(node) {
            self.visit(&child, indent, depth + 1);
        }
    }

    fn visit(&mut self, node: &Node, indent: usize, depth: usize) { … 85 lines; calls parent, is_function, is_anonymous, is_file_wrapper, visit_children, emit }
}

/// The function in `() => …`, `memo(() => …)` or `forwardRef(function () {…})`.
fn first_function<'a>(value: &Node<'a>, depth: usize) -> Option<Node<'a>> {
    if is_function(value) {
        return Some(*value);
    }
    if value.kind() == "call_expression" && depth < 4 && !is_method_call(value) {
        return children(&value.child_by_field_name("arguments")?).iter().find_map(|a| first_function(a, depth + 1));
    }
    None
}

/// `items.map(x => …)` produces data, unlike `memo(() => …)`, which produces a component.
fn is_method_call(call: &Node) -> bool {
    call.child_by_field_name("function").is_some_and(|f| f.kind() == "member_expression")
}

// ─── Definitions ────────────────────────────────────────────────────────────

/// Names of the functions and types a file defines.
pub fn definitions(content: &str, ext: &str) -> Vec<String> { … 40 lines; calls is_function, text, is_type, first_function, children, walk }
```

### web/src/app/layout.tsx
entry point · full
```tsx
import type { Metadata } from 'next';
import './globals.css';
import { UpdateManager } from '@/components/UpdateManager';

export const metadata: Metadata = {
  title: 'repomd — The Codebase Context Compiler',
  description: 'Any repo. One command. Perfect context. Aggressively structured for LLMs.',
  viewport: 'width=device-width, initial-scale=1, maximum-scale=1',
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <body>
        <UpdateManager />
        <header className="header">

          <a href="/" className="logo">
            <span className="glitch-text" data-text="repomd">repomd</span>
          </a>
          <nav className="nav-links">
            <a href="https://github.com/repomd/repomd" target="_blank" rel="noopener noreferrer">GitHub</a>
            <a href="/docs">Docs</a>
            <a href="/api-reference">API</a>
          </nav>
        </header>
        {children}
        <footer className="footer">
          INITIATIVE OF REPOMD.DEV SYSTEM &copy; {new Date().getFullYear()} // OPEN SOURCE. MIT LICENSED.
        </footer>
      </body>
    </html>
  );
}
```

### core/src/render.rs
code · long bodies folded · used by 3 files
```rust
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
    pub fn new(options: &Options, preset: Option<Preset>, files: &[&ScoredFile]) -> Self { … 30 lines; calls language, manifest }
}

/// Version and direct dependencies of the project. The manifests nearest to the root describe it;
/// deeper ones belong to examples or parts of it.
fn manifest(files: &[&ScoredFile]) -> (Option<String>, Vec<String>) { … 19 lines; calls read_manifest, file_name }

fn read_manifest(name: &str, content: &str) -> Option<(Option<String>, Vec<String>)> { … 29 lines }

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
) -> String { … 14 lines; calls body, count_tokens, head, tail }

fn head(o: &Overview, blocks: &[Block], omitted: &[Omission], source: usize, body: usize, names: usize) -> String { … 59 lines; calls file_name }

fn tail(omitted: &[Omission], names: usize) -> String { … 27 lines; calls from }
```

### core/src/ingest.rs
code · long bodies folded · used by 3 files
```rust
//! Walks a repository and decides, by content, which files are readable text.

use crate::discover::{classify_role, is_asset, is_generated_path, score, FileRole, ScoredFile};
use crate::{graph, secrets, Omission, OmitReason};
use ignore::WalkBuilder;
use rayon::prelude::*;
use std::path::Path;

/// Bigger files are almost always data dumps; they are reported, not read.
const MAX_FILE_BYTES: u64 = 1_000_000;

pub struct Scan {
    /// Readable files, most important first.
    pub files: Vec<ScoredFile>,
    /// Files that were left out while scanning, with the reason.
    pub omitted: Vec<Omission>,
    /// For each file in `files`, the indexes of the files it imports.
    pub imports: Vec<Vec<usize>>,
}

/// Decodes text, or returns `None` for binary content. The extension is not consulted:
/// `.ts` is a video type to MIME tables, and `.go` or `.vue` are unknown to them.
pub fn decode_text(bytes: &[u8]) -> Option<String> { … 22 lines; calls decode_text }

fn read(full: &Path, path: &str) -> Result<ScoredFile, OmitReason> { … 26 lines; calls is_sensitive_file, is_asset, is_generated_path, decode_text, is_own_output, classify_role }

pub fn scan(root: &Path) -> anyhow::Result<Scan> { … 68 lines; calls file_name, imports, score }

#[cfg(test)]
mod tests { … 10 lines of tests }
```

### core/src/compress.rs
code · long bodies folded · used by 2 files
```rust
//! Four levels of detail for one file.
//!
//! | level | preset     | code                                         |
//! |-------|------------|----------------------------------------------|
//! | 1     | light      | everything, extra blank lines removed        |
//! | 2     | medium     | short functions whole, long bodies folded    |
//! | 3     | aggressive | signatures, types, documentation             |
//! | 4     | ultra      | one line per symbol, with line numbers       |

use crate::discover::{extension, FileRole};
use crate::syntax::{self, FoldOptions};
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

pub struct Compressed {
    pub text: String,
    /// What the reader is looking at: "full", "long bodies folded", "signatures", "outline", …
    pub detail: &'static str,
}

pub struct Context<'a> {
    /// Names defined in the repository, per language family.
    pub known: &'a HashMap<&'static str, HashSet<String>>,
    pub include_tests: bool,
}

pub fn compress(path: &str, content: &str, role: FileRole, level: u8, cx: &Context) -> Compressed { … 22 lines; calls extension, tidy, docs, stylesheet, data, config }

/// Trailing spaces off, runs of blank lines collapsed to one.
pub fn tidy(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut blank = true; // Swallows blank lines at the start.
    for line in content.lines().map(str::trim_end) {
        if line.is_empty() && blank {
            continue;
        }
        blank = line.is_empty();
        out.push_str(line);
        out.push('\n');
    }
    out.truncate(out.trim_end().len());
    out
}

// ─── Code ───────────────────────────────────────────────────────────────────

fn code(content: &str, ext: &str, level: u8, cx: &Context) -> (String, &'static str) {
    let detail = match level {
        2 => "long bodies folded",
        3 => "signatures",
        _ => "outline, line numbers from the original file",
    };
    let text = match ext {
        "vue" | "svelte" | "html" | "htm" | "astro" => component(content, level, cx),
        _ => script(content, ext, level, 1, cx),
    };
    (text, detail)
}

fn script(content: &str, ext: &str, level: u8, first_line: usize, cx: &Context) -> String { … 15 lines; calls family, outline, shorten_outline, fold, fold_braces }

/// Very long outlines keep the top-level symbols first.
fn shorten_outline(outline: Vec<String>) -> String {
    const MAX: usize = 150;
    let total = outline.len();
    let mut lines = outline;
    if total > MAX {
        lines.retain(|l| !l.split_once(": ").is_some_and(|(_, symbol)| symbol.starts_with(' ')));
        lines.truncate(MAX);
        lines.push(format!("… {} more symbols", total - lines.len()));
    }
    lines.join("\n")
}

/// Fallback for brace languages without a bundled grammar (Kotlin, C#, Swift, Dart, …):
/// folds blocks that follow a parameter list.
fn fold_braces(content: &str, max_lines: usize) -> String { … 30 lines }

/// Vue, Svelte, Astro and HTML: scripts are handled as code, markup and styles separately.
fn component(content: &str, level: u8, cx: &Context) -> String { … 28 lines; calls markup }

fn markup(html: &str, level: u8) -> String { … 22 lines }

// ─── Everything else ────────────────────────────────────────────────────────

fn docs(path: &str, content: &str, level: u8) -> (String, &'static str) { … 59 lines; calls is_underline }

fn is_underline(title: &str, line: &str) -> bool {
    let line = line.trim_end();
    let mark = line.chars().next().unwrap_or(' ');
    "=-~^\"*+#".contains(mark)
        && line.len() >= 3
        && line.chars().all(|c| c == mark)
        && title.chars().next().is_some_and(char::is_alphanumeric)
        && line.len() >= title.trim_end().chars().count()
}

fn stylesheet(content: &str, level: u8) -> String { … 21 lines }

fn clip(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_string(),
    }
}

fn data(content: &str, ext: &str, level: u8) -> String { … 20 lines; calls shape, clip }

/// `{ "users": [{ "id": number, "name": string }, … 41 more] }`
fn shape(value: &Value, depth: usize, max_depth: usize) -> String { … 25 lines; calls shape, from }

fn config(content: &str, level: u8) -> String { … 17 lines; calls clip }
```

### core/src/plan.rs
code · long bodies folded · used by 2 files
```rust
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
pub fn omit_where(scan: &mut Scan, reason: OmitReason, matches: impl Fn(&ScoredFile) -> bool) { … 17 lines }

/// Function and type names that identify something in this repository.
fn known_names(files: &[ScoredFile]) -> HashMap<&'static str, HashSet<String>> { … 21 lines; calls extension, family, definitions }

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

pub fn build(scan: Scan, options: &Options) -> anyhow::Result<Planned> { … 101 lines; calls known_names, start_level, variants, count_tokens, frame_budget, pack }

/// Room for the overview, file tree and list of omissions when everything else fits.
fn frame_budget(budget: usize, files: usize) -> usize {
    budget.saturating_sub(files + budget / 50).max(budget / 8)
}

/// Chooses a variant for every item. `items` are in order of importance.
fn pack(items: &mut [Item], room: usize) { … 21 lines; calls add_smallest, upgrade }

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
fn upgrade(items: &mut [Item], used: &mut usize, room: usize, level: u8, matches: impl Fn(&ScoredFile) -> bool) { … 14 lines }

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
```

### core/src/graph.rs
code · signatures · used by 1 file
```rust
//! Which file imports which. Used to rank files and to say "used by N files".

// imports: crate::discover::extension, regex::Regex, std::collections, std::sync::OnceLock

struct Patterns {
    js: Regex,
    py_from: Regex,
    py_import: Regex,
    rs_mod: Regex,
    rs_path: Regex,
    go: Regex,
    dotted: Regex,
    include: Regex,
}

fn patterns() -> &'static Patterns { … 14 lines }

/// Index of repository paths by "module path": no extension, `index`/`__init__`/`mod` folded into the folder.
struct Index {
    exact: HashMap<String, usize>,
    by_last: HashMap<String, Vec<(String, usize)>>,
    by_dir: HashMap<String, Vec<usize>>,
}

fn module_path(path: &str) -> String { … 10 lines }

fn normalize(base_dir: &str, relative: &str) -> String { … 11 lines }

fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

impl Index {
    fn new(paths: &[&str]) -> Self { … 10 lines; calls module_path, parent }

    fn exact(&self, path: &str) -> Option<usize> {
        self.exact.get(path).or_else(|| self.exact.get(&module_path(path))).copied()
    }

    /// A file whose module path ends with `suffix` on a folder boundary, if there is exactly one.
    fn suffix(&self, suffix: &str) -> Option<usize> { … 5 lines; calls module_path }
}

/// `result[i]` lists the files that file `i` imports.
pub fn imports(files: &[(&str, &str)]) -> Vec<Vec<usize>> { … 14 lines; calls resolve }

fn resolve(path: &str, content: &str, index: &Index, found: &mut HashSet<usize>) { … 95 lines; calls patterns, parent, extension, exact, normalize, suffix }

#[cfg(test)]
mod tests { … 66 lines of tests }
```

### core/src/focus.rs
code · long bodies folded · used by 1 file
```rust
//! `--focus "login session"`: the files that matter for the task stay whole, the rest shrinks.

use crate::discover::extension;
use crate::ingest::Scan;
use crate::syntax;
use rayon::prelude::*;

const MAX_FOCUS_FILES: usize = 12;

fn terms(query: &str) -> Vec<String> { … 13 lines }

/// Marks the best matches as focused and moves them, then their direct neighbours, to the front.
pub fn apply(scan: &mut Scan, query: &str) -> anyhow::Result<()> { … 53 lines; calls terms, definitions, extension, fold }

#[cfg(test)]
mod tests { … 6 lines of tests }
```

### core/src/secrets.rs
code · long bodies folded · used by 1 file
```rust
//! The output is meant to be pasted into a chat, so credentials must not travel with it.

use crate::discover::{extension, file_name};
use regex::Regex;
use std::sync::OnceLock;

/// Files whose whole purpose is to hold credentials.
pub fn is_sensitive_file(path: &str) -> bool { … 24 lines; calls file_name }

fn pattern() -> &'static Regex { … 14 lines }

/// Replaces well-known key formats and returns how many were found.
pub fn redact(content: String) -> (String, usize) {
    let found = pattern().find_iter(&content).count();
    if found == 0 {
        return (content, 0);
    }
    (pattern().replace_all(&content, "[secret removed by repomd]").into_owned(), found)
}

#[cfg(test)]
mod tests { … 26 lines of tests }
```

### web/src/components/UpdateManager.tsx
code · long bodies folded · used by 1 file
```tsx
'use client';

import { useState, useEffect, useCallback } from 'react';

const POLL_INTERVAL = 30000; // 30 seconds
const IDLE_TIMEOUT = 300000; // 5 minutes

export function UpdateManager() { … 61 lines; calls checkVersion }
```

### web/src/app/api/version/route.ts
code · signatures
```ts
// imports: next/server

export async function GET() { … 8 lines }
```

### web/src/app/page.tsx
code · long bodies folded
```tsx
'use client';

import { useState } from 'react';

export default function Home() { … 143 lines }
```

### web/next.config.mjs
config · full
```js
/** @type {import('next').NextConfig} */
const nextConfig = {};

export default nextConfig;
```

### web/postcss.config.mjs
config · full
```js
/** @type {import('postcss-load-config').Config} */
const config = {
  plugins: {
    tailwindcss: {},
  },
};

export default config;
```

### benchmarks/run.py
code · signatures
```python
"""Measures repomd on real repositories. …"""

# imports: json, platform, re, statistics, subprocess, sys, tempfile, time, concurrent.futures, pathlib, tiktoken

HERE = Path(__file__).resolve().parent
PRESETS = ["light", "medium", "aggressive", "ultra"]
NO_LIMIT = "100000000"
BUDGET = 50_000
TIMED_RUNS = 3

REPOS = [ … 10 lines ]

CODE = {".py", ".js", ".jsx", ".ts", ".tsx", ".mjs", ".cjs", ".go", ".rs", ".java"}

DEFINITION = re.compile(
    r"^[ \t]*(?:(?:export|default|declare|abstract|public|private|protected|static|final|async|const|unsafe|pub(?:\([^)]*\))?)[ \t]+)*"
    r"(?:def|class|function|fn|func|struct|enum|trait|interface|type)[ \t]+(?:\([^)]*\)[ \t]*)?([A-Za-z_]\w{2,})",
    re.M,
)

encoder = tiktoken.get_encoding("cl100k_base")

def tokens(text):
    return len(encoder.encode(text, disallowed_special=()))

def clone(repo, ref, target):
    … 8 lines

def run(binary, source, output, *options):
    … 6 lines

def original(source, path):
    """The text a file contributes. Rust test modules inside a file count as tests, which repomd leaves out."""
    … 4 lines

def names_kept(source, stats, text):
    """Share of the function and type names in the shown code files that can still be found in the output."""
    … 6 lines; calls original

def measure(binary, repo, ref, language, folder):
    … 33 lines; calls tokens, original, names_kept

def percent(x):
    return f"{x * 100:.0f}%"

def report(rows, version):
    … 58 lines; calls ratio, percent

def main():
    … 13 lines; calls measure, report

if __name__ == "__main__":
    main()
```

### web/tailwind.config.ts
config · full
```ts
import type { Config } from "tailwindcss";

const config: Config = {
  content: [
    "./src/pages/**/*.{js,ts,jsx,tsx,mdx}",
    "./src/components/**/*.{js,ts,jsx,tsx,mdx}",
    "./src/app/**/*.{js,ts,jsx,tsx,mdx}",
  ],
  theme: {
    extend: {
      backgroundImage: {
        "gradient-radial": "radial-gradient(var(--tw-gradient-stops))",
        "gradient-conic":
          "conic-gradient(from 180deg at 50% 50%, var(--tw-gradient-stops))",
      },
    },
  },
  plugins: [],
};
export default config;
```

### .github/workflows/ci.yml
config · comments removed
```yaml
name: CI
on:
  push:
  pull_request:
permissions:
  contents: read
concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true
env:
  CARGO_TERM_COLOR: never
jobs:
  test:
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
… 59 more lines
```

### Cargo.toml
config · full
```toml
[workspace]
members = ["core", "cli", "api"]
resolver = "2"
```

### api/Cargo.toml
config · full
```toml
[package]
name = "repomd-api"
version = "0.1.0"
edition = "2021"

[dependencies]
repomd-core = { path = "../core" }
axum = "0.7"
tokio = { version = "1.35", features = ["full", "rt-multi-thread"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tower-http = { version = "0.5", features = ["cors", "trace"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
uuid = { version = "1.6", features = ["v4", "fast-rng"] }
```

### api/Dockerfile
config · full
```dockerfile
# Syntax: docker/dockerfile:1
# Same Debian release as the image below, otherwise the binary asks for a newer glibc.
FROM rust:1-slim-bookworm AS builder

WORKDIR /usr/src/repomd
COPY . .
RUN cargo build --locked --release --bin repomd-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates git && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/src/repomd/target/release/repomd-api /usr/local/bin/
CMD ["repomd-api"]
EXPOSE 8080
```

### cli/Cargo.toml
config · comments removed
```toml
[package]
name = "repomd"
version = "1.7.0"
edition = "2021"
description = "Any repo. One command. Perfect context. Semantic compression for LLMs."
authors = ["Ardelyo <rilardelyo@gmail.com>"]
license = "MIT"
repository = "https://github.com/ardelyo/repomd"
homepage = "https://github.com/ardelyo/repomd"
keywords = ["llm", "context", "repository", "compression", "ai"]
categories = ["development-tools", "command-line-utilities"]
[[bin]]
name = "repomd"
path = "src/main.rs"
[dependencies]
repomd-core = { path = "../core" }
clap = { version = "4.4", features = ["derive"] }
anyhow = "1.0"
arboard = "3.3"
console = "0.15"
… 5 more lines
```

### core/Cargo.toml
config · comments removed
```toml
[package]
name = "repomd-core"
version = "1.7.0"
edition = "2021"
description = "Core semantic compression and repository analysis for repomd"
authors = ["Ardelyo <rilardelyo@gmail.com>"]
license = "MIT"
repository = "https://github.com/ardelyo/repomd"
homepage = "https://github.com/ardelyo/repomd"
keywords = ["llm", "context", "repository", "compression", "ai"]
categories = ["development-tools", "command-line-utilities"]
[dependencies]
tempfile = "3.10"
ignore = "0.4"
tiktoken-rs = "0.6"
anyhow = "1.0"
rayon = "1.10"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"
… 12 more lines
```

### extensions/github-action/action.yml
config · comments removed
```yaml
name: 'Generate repomd Context'
description: 'Automatically generate a repo.md file containing compressed codebase context'
branding:
  icon: 'file-text'
  color: 'blue'
inputs:
  preset:
    description: 'light, medium, aggressive or ultra. Empty decides per file, as much detail as fits.'
    required: false
    default: ''
  max_tokens:
    description: 'Target token budget'
    required: false
    default: '50000'
  output:
    description: 'Output file name'
    required: false
    default: 'repo.md'
runs:
  using: 'composite'
… 11 more lines
```

### rustfmt.toml
config · full
```toml
max_width = 120
use_small_heuristics = "Max"
```

### web/.eslintrc.json
config · full
```json
{
  "extends": "next/core-web-vitals"
}
```

### web/Dockerfile
config · comments removed
```dockerfile
FROM node:18-alpine AS base
FROM base AS deps
RUN apk add --no-cache libc6-compat
WORKDIR /app
COPY package.json package-lock.json* ./
RUN npm ci
FROM base AS builder
WORKDIR /app
COPY --from=deps /app/node_modules ./node_modules
COPY . .
ENV NEXT_TELEMETRY_DISABLED 1
RUN npm run build
FROM base AS runner
WORKDIR /app
ENV NODE_ENV production
ENV NEXT_TELEMETRY_DISABLED 1
RUN addgroup --system --gid 1001 nodejs
RUN adduser --system --uid 1001 nextjs
COPY --from=builder /app/public ./public
COPY --from=builder --chown=nextjs:nodejs /app/.next/standalone ./
… 4 more lines
```

### web/package.json
config · comments removed
```json
{
  "name": "web",
  "version": "0.1.0",
  "private": true,
  "scripts": {
    "dev": "next dev",
    "build": "next build",
    "start": "next start",
    "lint": "next lint"
  },
  "dependencies": {
    "react": "^18",
    "react-dom": "^18",
    "next": "14.2.3"
  },
  "devDependencies": {
    "typescript": "^5",
    "@types/node": "^20",
    "@types/react": "^18",
    "@types/react-dom": "^18",
… 6 more lines
```

### web/tsconfig.json
config · comments removed
```json
{
  "compilerOptions": {
    "lib": ["dom", "dom.iterable", "esnext"],
    "allowJs": true,
    "skipLibCheck": true,
    "strict": true,
    "noEmit": true,
    "esModuleInterop": true,
    "module": "esnext",
    "moduleResolution": "bundler",
    "resolveJsonModule": true,
    "isolatedModules": true,
    "jsx": "preserve",
    "incremental": true,
    "plugins": [
      {
        "name": "next"
      }
    ],
    "paths": {
… 6 more lines
```

### web/README.md
docs · headings
```markdown
## Getting Started
## Learn More
## Deploy on Vercel
```

### web/src/app/globals.css
styles · design tokens · used by 1 file
```css
/* 88 rules, 9 variables */
```

### .gitignore
config · comments removed
```
## 🦀 Rust
/target/
**/*.rs.bk
## 🐍 Python
__pycache__/
*.py[cod]
*$py.class
.venv/
venv/
ENV/
env/
.env
.pytest_cache/
.coverage
htmlcov/
*.log
## 📊 Benchmark & Reports
*.png
*.jpg
*.jpeg
… 25 more lines
```

### web/.gitignore
config · comments removed
```
/node_modules
/.pnp
.pnp.js
.yarn/install-state.gz
/coverage
/.next/
/out/
/build
.DS_Store
*.pem
npm-debug.log*
yarn-debug.log*
yarn-error.log*
.env*.local
.vercel
*.tsbuildinfo
next-env.d.ts
```

### benchmarks/RESULTS.md
docs · headings
```markdown
# Benchmark results
## How much smaller each preset is
## How much of the code can still be found
## Default run: at most 50,000 tokens
## Method
```

### benchmarks/results.json
data · shape of the data
```json
{
  "rows": [{ 8 keys }, … 7 more],
  "version": string,
}
```

## Left out

- tests (3): cli/tests/cli.rs, core/tests/pipeline.rs, examples/format_test.py
- generated or vendored (2): Cargo.lock, web/package-lock.json
- license text (1): LICENSE
- earlier repomd output (1): examples/repo.md
- binary or media (1): web/src/app/favicon.ico
