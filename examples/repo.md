<!-- repomd:output -->
# repomd

This is the repomd repository in one file, made by repomd. Preset ultra: outline: one line per symbol, with line numbers.
`… 42 lines` marks code that was left out; `calls x` names functions of this repository used there. Ask for the original file when you need the hidden part.

## Overview

- Languages: Rust 83%, CSS 6%, Python 5%, TypeScript 5%
- Main dependencies: axum, repomd-core, serde, serde_json, tokio, tower-http, tracing, tracing-subscriber, uuid, anyhow, arboard, clap, console, dialoguer, indicatif
- Entry points: cli/src/main.rs, api/src/main.rs, core/src/lib.rs, web/src/app/layout.tsx
- Most imported (by how many files): core/src/discover.rs (8), core/src/ingest.rs (3), core/src/render.rs (3), core/src/syntax.rs (3), core/src/compress.rs (2), core/src/plan.rs (2)
- Files: 39 shown, 8 left out (listed at the end)
- Size: about 7.2k tokens, from 51k in the original files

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
| `light` | @LIGHT@ | Semua kode, hanya baris kosong berlebih yang dihapus |
| `medium` | @MEDIUM@ | Fungsi pendek utuh, isi fungsi panjang dilipat |
| `aggressive` | @AGGRESSIVE@ | Signature, tipe, dan komentar dokumentasi |
| `ultra` | @ULTRA@ | Kerangka: satu baris per simbol, dengan nomor baris |

## Benchmark

Angka di atas adalah median dari delapan repositori publik, diukur dengan menjalankan binary `repomd` dan menghitung token di file yang benar-benar ditulisnya. Tabel per repositori dan metodenya ada di [`benchmarks/RESULTS.md`](./benchmarks/RESULTS.md); skripnya di [`benchmarks/run.py`](./benchmarks/run.py).

## Kontribusi · Contributing

Kontribusi, laporan masalah, dan permintaan fitur sangat disambut baik. Silakan buka [issue](https://github.com/ardelyo/repomd/issues) atau ajukan pull request. Pastikan setiap perubahan disertai pengujian yang relevan.

## Lisensi · License

Didistribusikan di bawah Lisensi MIT. Lihat [`LICENSE`](./LICENSE) untuk informasi lebih lanjut.
````

### core/src/discover.rs
code · outline, line numbers from the original file · used by 8 files
```rust
6: pub enum FileRole
19: impl FileRole
20:   fn weight(self) -> f32
33:   pub fn label(self) -> &'static str
51: pub struct ScoredFile
64: pub fn file_name(path: &str) -> &str
68: pub fn extension(path: &str) -> String
73: pub fn is_asset(path: &str) -> bool
131: pub fn is_generated_path(path: &str) -> bool
161: fn is_generated_content(ext: &str, content: &str) -> bool
174: fn is_test(path: &str) -> bool
195: pub fn classify_role(path: &str, content: &str) -> FileRole
236: pub fn score(path: &str, content: &str, role: FileRole, usage: f32) -> f32
270: fn logic_density(content: &str) -> f32
299: pub fn language(path: &str) -> Option<(&'static str, &'static str)>
```

### cli/src/main.rs
entry point · outline, line numbers from the original file
```rust
28: struct Cli
37: enum Commands
49: struct GenerateArgs
96: struct InspectArgs
107: enum PresetArg
118: impl From<PresetArg> for Preset
119:   fn from(p: PresetArg) -> Preset
129: fn parse_tokens(text: &str) -> Result<usize, String>
145: fn s<D>(value: D) -> StyledObject<D>
149: fn grouped(n: usize) -> String
161: fn plural(n: usize, word: &str) -> String
165: fn bar(percent: usize) -> String
170: fn spinner(message: String) -> ProgressBar
178: fn print_summary(stats: &GenerationStats, destination: &str)
248: fn print_files(stats: &GenerationStats)
265: fn wizard() -> anyhow::Result<GenerateArgs>
312: fn generate(args: GenerateArgs) -> anyhow::Result<()>
385: fn inspect(args: InspectArgs) -> anyhow::Result<()>
412: fn show_config()
420: fn show_update()
426: fn main()
```

### api/src/main.rs
entry point · outline, line numbers from the original file
```rust
13: struct GenerateRequest
23: struct GenerateOptions
29: struct GenerateResponse
36: struct ResponseStats
42: type ApiError = (StatusCode, Json<serde_json::Value>);
44: fn error(status: StatusCode, message: impl ToString) -> ApiError
49: fn local_paths_allowed() -> bool
53: fn to_config(request: GenerateRequest, allow_local: bool) -> Result<Config, ApiError>
78: async fn generate_context(Json(request): Json<GenerateRequest>) -> Result<Json<GenerateResponse>, ApiError>
92: async fn health_check() -> &'static str
97: async fn main()
```

### core/src/lib.rs
entry point · outline, line numbers from the original file
```rust
6: pub mod compress;
7: pub mod discover;
8: pub mod focus;
9: pub mod graph;
10: pub mod ingest;
11: pub mod plan;
12: pub mod render;
13: pub mod secrets;
14: pub mod syntax;
28: pub enum Preset
36: impl Preset
39:   pub fn from_level(level: u8) -> Option<Preset>
43:   pub fn from_name(name: &str) -> Option<Preset>
47:   pub fn level(self) -> u8
51:   pub fn name(self) -> &'static str
60:   pub fn describe(self) -> &'static str
72: pub struct Config
85: impl Default for Config
86:   fn default() -> Self
100: pub enum OmitReason
113: impl OmitReason
114:   pub fn label(self) -> &'static str
131: pub struct Omission
137: pub struct GenerateResult
143: pub struct GenerationStats
168: pub struct FileDetail
180: pub struct SourceContext
187: fn github_shorthand(source: &str) -> Option<String>
195: pub fn is_remote(source: &str) -> bool
200: pub fn resolve_source(source: &str) -> anyhow::Result<SourceContext>
232: pub fn count_tokens(text: &str) -> usize
239: pub fn generate(config: Config) -> anyhow::Result<String>
243: pub fn generate_with_stats(config: Config) -> anyhow::Result<GenerateResult>
```

### core/src/syntax.rs
code · outline, line numbers from the original file · used by 3 files
```rust
20: pub struct FoldOptions<'a>
33: fn grammar(ext: &str) -> Option<Language>
51: pub fn family(ext: &str) -> &'static str
67: fn parse(content: &str, ext: &str) -> Option<Tree>
73: fn hash_comments(ext: &str) -> bool
77: fn is_function(node: &Node) -> bool
102: fn is_anonymous(node: &Node) -> bool
114: fn is_type(node: &Node) -> bool
145: fn is_comment(node: &Node) -> bool
149: fn text<'a>(node: &Node, src: &'a str) -> &'a str
153: fn children<'a>(node: &Node<'a>) -> Vec<Node<'a>>
158: fn line_count(s: &str) -> usize
163: fn inner_lines(body: &str) -> usize
173: fn is_suite_call(node: &Node, src: &str) -> bool
180: fn function_argument<'a>(call: &Node<'a>) -> Option<Node<'a>>
186: fn is_file_wrapper(node: &Node, src: &str) -> bool
194: fn is_test_module(node: &Node, src: &str) -> bool
205: fn contains_function(node: &Node, depth: usize) -> bool
211: struct Folder<'a>
218: pub fn fold(content: &str, ext: &str, opts: &FoldOptions) -> Option<String>
243: impl<'a> Folder<'a>
244:   fn replace(&mut self, start: usize, end: usize, with: String)
250:   fn visit(&mut self, node: &Node, depth: usize)
282:   fn visit_children(&mut self, node: &Node, depth: usize)
288:   fn body(&mut self, body: &Node)
314:   fn calls(&self, body: &Node) -> Vec<String>
351:   fn literal(&mut self, node: &Node) -> bool
404:   fn comment(&mut self, node: &Node)
441:   fn squash_imports(&mut self, root: &Node)
478: fn import_names(raw: &str, kind: &str, ext: &str) -> Vec<String>
500: fn docstring<'a>(body: &Node, src: &'a str) -> Option<&'a str>
507: fn shorten_doc(doc: &str) -> String
528: struct Outline<'a>
536: pub fn outline(content: &str, ext: &str, first_line: usize) -> Option<Vec<String>>
543: impl Outline<'_>
544:   fn emit(&mut self, start: &Node, end_byte: usize, indent: usize, prefix: &str)
559:   fn visit_children(&mut self, node: &Node, indent: usize, depth: usize)
565:   fn visit(&mut self, node: &Node, indent: usize, depth: usize)
655: fn first_function<'a>(value: &Node<'a>, depth: usize) -> Option<Node<'a>>
666: fn is_method_call(call: &Node) -> bool
673: pub fn definitions(content: &str, ext: &str) -> Vec<String>
```

### web/src/app/layout.tsx
entry point · outline, line numbers from the original file
```tsx
6: export const metadata
12: export default function RootLayout({ children, }: { children: React.ReactNode; })
```

### core/src/render.rs
code · outline, line numbers from the original file · used by 3 files
```rust
11: pub fn is_own_output(text: &str) -> bool
18: pub struct Block<'a>
25: pub struct Overview
36: impl Overview
37:   pub fn new(options: &Options, preset: Option<Preset>, files: &[&ScoredFile]) -> Self
73: fn manifest(files: &[&ScoredFile]) -> (Option<String>, Vec<String>)
95: fn read_manifest(name: &str, content: &str) -> Option<(Option<String>, Vec<String>)>
127: fn rounded(n: usize) -> String
138: pub fn file_block(file: &ScoredFile, detail: &str, text: &str) -> String
149: fn body(blocks: &[Block]) -> String
154: pub fn document( overview: &Overview, blocks: &[Block], omitted: &[Omission], source_tokens: usize, frame_tokens: usize, ) -> String
177: fn head(o: &Overview, blocks: &[Block], omitted: &[Omission], source: usize, body: usize, names: usize) -> String
239: fn tail(omitted: &[Omission], names: usize) -> String
```

### core/src/ingest.rs
code · outline, line numbers from the original file · used by 3 files
```rust
12: pub struct Scan
23: pub fn decode_text(bytes: &[u8]) -> Option<String>
48: fn read(full: &Path, path: &str) -> Result<ScoredFile, OmitReason>
77: pub fn scan(root: &Path) -> anyhow::Result<Scan>
```

### core/src/compress.rs
code · outline, line numbers from the original file · used by 2 files
```rust
17: pub struct Compressed
23: pub struct Context<'a>
29: pub fn compress(path: &str, content: &str, role: FileRole, level: u8, cx: &Context) -> Compressed
55: pub fn tidy(content: &str) -> String
72: fn code(content: &str, ext: &str, level: u8, cx: &Context) -> (String, &'static str)
85: fn script(content: &str, ext: &str, level: u8, first_line: usize, cx: &Context) -> String
104: fn shorten_outline(outline: Vec<String>) -> String
118: fn fold_braces(content: &str, max_lines: usize) -> String
152: fn component(content: &str, level: u8, cx: &Context) -> String
183: fn markup(html: &str, level: u8) -> String
210: fn docs(path: &str, content: &str, level: u8) -> (String, &'static str)
272: fn is_underline(title: &str, line: &str) -> bool
282: fn stylesheet(content: &str, level: u8) -> String
306: fn clip(text: &str, max_chars: usize) -> String
313: fn data(content: &str, ext: &str, level: u8) -> String
337: fn shape(value: &Value, depth: usize, max_depth: usize) -> String
365: fn config(content: &str, level: u8) -> String
```

### core/src/plan.rs
code · outline, line numbers from the original file · used by 2 files
```rust
15: pub struct Options
24: pub struct Planned
30: struct Variant
37: struct Item
45: impl Item
46:   fn cost(&self) -> usize
52: pub fn omit_where(scan: &mut Scan, reason: OmitReason, matches: impl Fn(&ScoredFile) -> bool)
73: fn known_names(files: &[ScoredFile]) -> HashMap<&'static str, HashSet<String>>
97: fn variants(file: &ScoredFile, from: u8, to: u8, cx: &Context) -> Vec<Variant>
111: fn start_level(file: &ScoredFile, preset: Option<Preset>, has_focus: bool) -> u8
122: pub fn build(scan: Scan, options: &Options) -> anyhow::Result<Planned>
227: fn frame_budget(budget: usize, files: usize) -> usize
232: fn pack(items: &mut [Item], room: usize)
256: fn is_code(file: &ScoredFile) -> bool
260: fn add_smallest( items: &mut [Item], used: &mut usize, limit: usize, largest: usize, matches: impl Fn(&ScoredFile) -> bool, )
278: fn upgrade(items: &mut [Item], used: &mut usize, room: usize, level: u8, matches: impl Fn(&ScoredFile) -> bool)
295: fn blocks(items: &[Item]) -> Vec<Block<'_>>
305: fn write(overview: &Overview, items: &[Item], omitted: &[Omission], frame_tokens: usize) -> String
```

### core/src/graph.rs
code · outline, line numbers from the original file · used by 1 file
```rust
8: struct Patterns
19: fn patterns() -> &'static Patterns
37: struct Index
43: fn module_path(path: &str) -> String
56: fn normalize(base_dir: &str, relative: &str) -> String
70: fn parent(path: &str) -> &str
74: impl Index
75:   fn new(paths: &[&str]) -> Self
88:   fn exact(&self, path: &str) -> Option<usize>
93:   fn suffix(&self, suffix: &str) -> Option<usize>
103: pub fn imports(files: &[(&str, &str)]) -> Vec<Vec<usize>>
120: fn resolve(path: &str, content: &str, index: &Index, found: &mut HashSet<usize>)
```

### core/src/focus.rs
code · outline, line numbers from the original file · used by 1 file
```rust
10: fn terms(query: &str) -> Vec<String>
27: pub fn apply(scan: &mut Scan, query: &str) -> anyhow::Result<()>
```

### core/src/secrets.rs
code · outline, line numbers from the original file · used by 1 file
```rust
8: pub fn is_sensitive_file(path: &str) -> bool
35: fn pattern() -> &'static Regex
53: pub fn redact(content: String) -> (String, usize)
```

### web/src/components/UpdateManager.tsx
code · outline, line numbers from the original file · used by 1 file
```tsx
8: export function UpdateManager()
```

### web/src/app/api/version/route.ts
code · outline, line numbers from the original file
```ts
3: export async function GET()
```

### web/src/app/page.tsx
code · outline, line numbers from the original file
```tsx
5: export default function Home()
```

### web/next.config.mjs
config · comments removed
```js
/** @type {import('next').NextConfig} */
const nextConfig = {};
export default nextConfig;
```

### web/postcss.config.mjs
config · comments removed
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
code · outline, line numbers from the original file
```python
55: def tokens(text)
59: def clone(repo, ref, target)
70: def run(binary, source, output, *options)
79: def original(source, path)
87: def names_kept(source, stats, text)
97: def measure(binary, repo, ref, language, folder)
133: def percent(x)
137: def report(rows, version)
198: def main()
```

### web/tailwind.config.ts
config · comments removed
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
… 34 more lines
```

### Cargo.toml
config · full
```toml
[workspace]
members = ["core", "cli", "api"]
resolver = "2"
```

### api/Cargo.toml
config · comments removed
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
config · comments removed
```dockerfile
FROM rust:1-slim AS builder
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
  "rows": […, … 7 more],
  "version": string,
}
```

## Left out

- tests (3): cli/tests/cli.rs, core/tests/pipeline.rs, examples/format_test.py
- generated or vendored (2): Cargo.lock, web/package-lock.json
- license text (1): LICENSE
- earlier repomd output (1): examples/repo.md
- binary or media (1): web/src/app/favicon.ico
