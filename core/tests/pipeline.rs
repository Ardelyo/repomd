//! End-to-end tests: build a small repository on disk, run the real pipeline,
//! and look at what a user would actually get in `repo.md`.

use repomd_core::{generate_with_stats, Config, GenerateResult};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn repo(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, content) in files {
        write(dir.path(), path, content.as_bytes());
    }
    dir
}

fn write(root: &Path, path: &str, bytes: &[u8]) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, bytes).unwrap();
}

fn config(dir: &TempDir, preset: u8) -> Config {
    Config {
        source: Some(dir.path().to_string_lossy().to_string()),
        target_tokens: Some(1_000_000),
        preset: Some(preset),
        ..Config::default()
    }
}

fn run(dir: &TempDir, preset: u8) -> GenerateResult {
    generate_with_stats(config(dir, preset)).unwrap()
}

/// A TypeScript module with a long body, so every preset has something to do.
fn long_ts() -> String {
    let mut s = String::from(
        "import { db } from './db';\n\n// plain comment about the module\nexport interface User { id: string; name: string }\n\n/** Loads a user by id. */\nexport async function loadUser(id: string): Promise<User> {\n",
    );
    for i in 0..60 {
        s.push_str(&format!("  const step{i} = await db.query('select {i}', id);\n\n\n"));
    }
    s.push_str("  return step0;\n}\n");
    s
}

// ─── File discovery ─────────────────────────────────────────────────────────

#[test]
fn source_files_with_non_text_mime_types_are_included() {
    let files = [
        ("src/service.ts", "export const marker_ts = 1;\n"),
        ("src/view.tsx", "export const marker_tsx = 1;\n"),
        ("src/server.go", "package main\n\nvar marker_go = 1\n"),
        ("src/App.vue", "<script>\nconst marker_vue = 1\n</script>\n"),
        ("src/Main.java", "class Main { int marker_java = 1; }\n"),
        ("src/index.php", "<?php $marker_php = 1;\n"),
        ("scripts/deploy.sh", "marker_sh=1\n"),
        ("src/app.kt", "val marker_kt = 1\n"),
        ("src/app.rb", "marker_rb = 1\n"),
        ("Dockerfile", "ENV marker_dockerfile=1\n"),
        ("config.toml", "marker_toml = 1\n"),
        ("ci.yml", "marker_yml: 1\n"),
    ];
    let dir = repo(&files);
    let md = run(&dir, 1).markdown;

    let missing: Vec<&str> = files
        .iter()
        .filter(|(path, content)| {
            let start = content.find("marker_").unwrap();
            let marker: String = content[start..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let _ = path;
            !md.contains(&marker)
        })
        .map(|(path, _)| *path)
        .collect();
    assert!(missing.is_empty(), "silently skipped: {missing:?}");
}

#[test]
fn binary_files_stay_out_even_with_a_source_extension() {
    let dir = repo(&[("src/a.py", "marker_text = 1\n")]);
    // An MPEG transport stream also uses the .ts extension.
    write(dir.path(), "clip.ts", b"G@\x00\x10\x00marker_binary\x00\x00\xff\xff");
    let md = run(&dir, 1).markdown;
    assert!(md.contains("marker_text"));
    assert!(!md.contains("marker_binary"));
}

#[test]
fn git_internals_are_never_read() {
    let dir = repo(&[
        ("src/a.py", "x = 1\n"),
        (".git/config", "[remote \"marker_git_internal\"]\n"),
        (".github/workflows/ci.yml", "name: marker_workflow\n"),
    ]);
    let md = run(&dir, 1).markdown;
    assert!(!md.contains("marker_git_internal"));
    assert!(md.contains("marker_workflow"));
}

#[test]
fn a_repo_inside_a_folder_named_build_is_not_treated_as_generated() {
    let outer = tempfile::tempdir().unwrap();
    write(outer.path(), "build/project/src/a.py", b"marker_kept = 1\n");
    write(outer.path(), "build/project/dist/out.py", b"marker_dist = 1\n");
    let result = generate_with_stats(Config {
        source: Some(outer.path().join("build/project").to_string_lossy().to_string()),
        target_tokens: Some(100_000),
        preset: Some(1),
        ..Config::default()
    })
    .unwrap();
    assert!(result.markdown.contains("marker_kept"));
    assert!(!result.markdown.contains("marker_dist"));
}

// ─── Presets ────────────────────────────────────────────────────────────────

#[test]
fn each_preset_is_smaller_than_the_one_before() {
    let dir = repo(&[("src/user.ts", &long_ts()), ("src/db.ts", "export const db = connect();\n")]);
    let sizes: Vec<usize> = (1..=4).map(|p| run(&dir, p).stats.total_tokens).collect();
    assert!(sizes.windows(2).all(|w| w[1] < w[0]), "light, medium, aggressive, ultra gave {sizes:?}");
}

#[test]
fn compressed_presets_keep_signatures_and_drop_bodies() {
    let dir = repo(&[("src/user.ts", &long_ts())]);
    let light = run(&dir, 1).markdown;
    assert!(light.contains("const step42"));
    for preset in 2..=4 {
        let md = run(&dir, preset).markdown;
        assert!(md.contains("loadUser(id: string): Promise<User>"), "preset {preset}:\n{md}");
        assert!(!md.contains("const step42"), "preset {preset}:\n{md}");
    }
}

// ─── Tests in the repository ────────────────────────────────────────────────

#[test]
fn test_files_follow_the_include_tests_option() {
    let dir = repo(&[("src/a.py", "x = 1\n"), ("tests/test_a.py", "def test_marker_in_suite():\n    assert True\n")]);
    let without = run(&dir, 1).markdown;
    assert!(!without.contains("test_marker_in_suite"));
    assert!(without.contains("test_a.py"), "a left-out file must still be reported");

    let mut with = config(&dir, 1);
    with.include_tests = true;
    assert!(generate_with_stats(with).unwrap().markdown.contains("test_marker_in_suite"));
}

// ─── Budget ─────────────────────────────────────────────────────────────────

#[test]
fn whole_output_fits_the_token_budget() {
    let body = long_ts();
    let files: Vec<(String, String)> =
        (0..40).map(|i| (format!("src/module{i}.ts"), body.replace("loadUser", &format!("loadUser{i}")))).collect();
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let dir = repo(&refs);
    let bpe = tiktoken_rs::cl100k_base().unwrap();
    for budget in [1_500, 4_000, 20_000] {
        let mut c = config(&dir, 1);
        c.target_tokens = Some(budget);
        let result = generate_with_stats(c).unwrap();
        let real = bpe.encode_with_special_tokens(&result.markdown).len();
        assert!(real <= budget, "budget {budget}, output is really {real} tokens");
        assert_eq!(real, result.stats.total_tokens, "reported token count must be the real one");
    }
}

// ─── Robustness ─────────────────────────────────────────────────────────────

#[test]
fn non_ascii_paths_and_data_do_not_crash() {
    let long = format!("nama,kota\n{}", "é日本,Yogyakarta — ☕\n".repeat(200));
    let dir =
        repo(&[("データ/とても長いフォルダ名/とても長いファイル名です.csv", &long), ("src/a.py", "x = 'halo ☕'\n")]);
    for preset in 1..=4 {
        run(&dir, preset);
    }
    let mut tight = config(&dir, 1);
    tight.target_tokens = Some(1_500);
    generate_with_stats(tight).unwrap();
}

#[test]
fn a_missing_source_is_an_error_that_names_it() {
    let err =
        generate_with_stats(Config { source: Some("no/such/folder-xyz".into()), ..Config::default() }).unwrap_err();
    assert!(err.to_string().contains("no/such/folder-xyz"), "{err}");
}

// ─── Choosing a preset, focus, and safety ───────────────────────────────────

#[test]
fn without_a_preset_everything_stays_full_when_it_fits() {
    let dir = repo(&[("src/user.ts", &long_ts())]);
    let pick = |budget| {
        let mut c = config(&dir, 1);
        c.preset = None;
        c.target_tokens = Some(budget);
        generate_with_stats(c).unwrap().stats
    };
    let roomy = pick(100_000);
    assert_eq!(roomy.preset_name, "light");
    assert!(roomy.automatic_preset);
    assert_ne!(pick(1_000).preset_name, "light");
}

#[test]
fn a_tight_budget_reports_what_would_be_enough() {
    let body = long_ts();
    let files: Vec<(String, String)> = (0..20).map(|i| (format!("src/m{i}.ts"), body.clone())).collect();
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let dir = repo(&refs);
    let mut c = config(&dir, 1);
    c.target_tokens = Some(3_000);
    let needed = generate_with_stats(c.clone()).unwrap().stats.tokens_for_full_preset;
    assert!(needed > 3_000);
    // Following the advice must really give every file at the chosen preset.
    c.target_tokens = Some(needed.div_ceil(1000) * 1000);
    let stats = generate_with_stats(c).unwrap().stats;
    assert_eq!(stats.files_included, 20);
    assert!(stats.file_details.iter().all(|f| f.compression_level == 1));
}

#[test]
fn focus_keeps_matching_files_whole_and_first() {
    let login = long_ts().replace("loadUser", "createSession");
    let dir = repo(&[
        ("src/auth/session.ts", &login),
        ("src/billing/invoice.ts", &long_ts().replace("loadUser", "sendInvoice")),
    ]);
    let mut c = config(&dir, 2);
    c.focus = Some("sessions".into());
    let result = generate_with_stats(c).unwrap();
    assert_eq!(result.stats.focus_files, ["src/auth/session.ts"]);
    assert_eq!(result.stats.file_details[0].path, "src/auth/session.ts");
    assert!(result.markdown.contains("Files that match the focus come first and are complete"));
    let (focused, rest) = result.markdown.split_once("### src/billing/invoice.ts").unwrap();
    assert!(focused.contains("const step42"));
    assert!(rest.contains("sendInvoice") && !rest.contains("const step42"));
}

#[test]
fn a_focus_that_matches_nothing_is_an_error() {
    let dir = repo(&[("src/a.py", "x = 1\n")]);
    let mut c = config(&dir, 1);
    c.focus = Some("quasar".into());
    assert!(generate_with_stats(c).unwrap_err().to_string().contains("quasar"));
}

#[test]
fn credentials_never_reach_the_output() {
    let key = format!("ghp_{}", "x9Y8".repeat(9));
    let code = format!("TOKEN = '{key}'\nname = 'ok'\n");
    let dir = repo(&[(".env", "PASSWORD=marker_password\n"), (".env.example", "PASSWORD=\n"), ("src/a.py", &code)]);
    let result = run(&dir, 1);
    assert!(!result.markdown.contains("marker_password"));
    assert!(!result.markdown.contains(&key));
    assert!(result.markdown.contains(".env.example"));
    assert_eq!(result.stats.secrets_removed, 1);
}

#[test]
fn earlier_output_is_not_fed_back() {
    let dir = repo(&[("src/a.py", "marker_code = 1\n")]);
    let first = run(&dir, 1).markdown;
    write(dir.path(), "docs/context.md", first.as_bytes());
    let second = run(&dir, 1).markdown;
    assert_eq!(second.matches("marker_code").count(), 1);
}

#[test]
fn markdown_files_cannot_break_out_of_their_fence() {
    let dir = repo(&[("README.md", "# Hi\n\n```bash\nnpm start\n```\n")]);
    assert!(run(&dir, 1).markdown.contains("````markdown\n# Hi"));
}

#[test]
fn hidden_code_names_the_repository_functions_it_calls() {
    let body = "  const a = 1;\n".repeat(20);
    let page =
        format!("import {{ loadUser }} from './user';\nexport function Page() {{\n{body}  return loadUser('1');\n}}\n");
    let dir = repo(&[("src/page.ts", &page), ("src/user.ts", "export function loadUser(id: string) { return id; }\n")]);
    let md = run(&dir, 2).markdown;
    assert!(md.contains("21 lines; calls loadUser"), "{md}");
    assert!(md.contains("used by 1 file"), "{md}");
}

#[test]
fn spare_budget_goes_to_the_most_important_files() {
    let body = long_ts();
    let mut files = vec![("src/db.ts".to_string(), body.replace("loadUser", "openDatabase"))];
    for i in 0..30 {
        let code = body.replace("loadUser", &format!("page{i}")).replace("./db", "../db");
        files.push((format!("src/pages/page{i}.ts"), code));
    }
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let dir = repo(&refs);
    let mut c = config(&dir, 1);
    c.preset = None;
    c.target_tokens = Some(12_000);
    let stats = generate_with_stats(c).unwrap().stats;
    assert_eq!(stats.files_included, 31, "every file must be there in some form");
    assert_eq!(stats.preset_name, "auto");
    assert_eq!((stats.file_details[0].path.as_str(), stats.file_details[0].detail.as_str()), ("src/db.ts", "full"));
    assert!(stats.total_tokens > 8_000, "only {} of 12000 tokens used", stats.total_tokens);
}

#[test]
fn source_code_is_not_pushed_out_by_documentation() {
    let app: String = (0..110).map(|i| format!("def handler_{i}(request):\n    return {i}\n\n")).collect();
    let page = format!("# Guide\n\n{}", "A paragraph that explains one part of the project.\n\n".repeat(30));
    let mut files =
        vec![("src/app.py".to_string(), app), ("src/run.py".to_string(), "from app import handler_1\n".to_string())];
    files.extend((0..150).map(|i| (format!("docs/page{i}.md"), page.clone())));
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let dir = repo(&refs);
    let mut c = config(&dir, 1);
    c.preset = None;
    c.target_tokens = Some(8_000);
    let stats = generate_with_stats(c).unwrap().stats;
    let left_out: Vec<&str> = stats.omitted.iter().map(|o| o.path.as_str()).collect();
    assert!(!left_out.contains(&"src/app.py"), "the only real module was left out for {} docs", stats.files_included);
}

#[test]
fn outlines_list_routes_but_not_array_callbacks() {
    let js = "const list = items.map((x) => {\n  return x;\n});\nlist.forEach((x) => {\n  use(x);\n});\napp.get('/users', (req, res) => {\n  res.send(list);\n});\nfunction keep() {\n  return 1;\n}\n";
    let dir = repo(&[("server.js", js)]);
    let md = run(&dir, 4).markdown;
    assert!(md.contains("```js\n7: app.get('/users')\n10: function keep()\n```"), "{md}");
}

#[test]
fn calls_are_matched_within_one_language_and_ignore_html_tags() {
    let page = format!(
        "export function Page() {{\n{}  resolve_it();\n  return <label>x</label>;\n}}\n",
        "  const a = 1;\n".repeat(20)
    );
    let dir = repo(&[
        ("web/page.tsx", &page),
        ("web/label.ts", "export function label() {}\n"),
        ("a.py", "def resolve_it():\n    pass\n"),
    ]);
    let md = run(&dir, 2).markdown;
    assert!(md.contains("{ … 22 lines }"), "{md}");
}

#[test]
fn hidden_code_does_not_list_generic_calls() {
    let body = "    let a = b.clone();\n".repeat(20);
    let code = format!(
        "pub fn clone() {{}}\npub fn hash_password() {{}}\npub fn login() {{\n{body}    hash_password();\n}}\n"
    );
    let dir = repo(&[("src/auth.rs", &code)]);
    let md = run(&dir, 2).markdown;
    assert!(md.contains("calls hash_password }"), "{md}");
}

#[test]
fn the_overview_describes_the_project_and_not_its_examples() {
    let dir = repo(&[
        ("package.json", r#"{"version": "3.1.4", "dependencies": {"react": "1"}}"#),
        ("examples/shop/package.json", r#"{"version": "9.9.9", "dependencies": {"left-pad": "1"}}"#),
        ("examples/shop/LICENSE.txt", "marker_license"),
        ("src/a.ts", "export const a = 1;\n"),
    ]);
    let md = run(&dir, 1).markdown;
    assert!(md.contains("- Version: 3.1.4\n- Main dependencies: react\n"), "{md}");
    assert!(!md.contains("marker_license"));
}

/// Every bundled grammar must load, fold a long body, and keep the signature.
#[test]
fn every_supported_language_folds_and_outlines() {
    let fill = |line: &str| line.repeat(30);
    let cases = [
        ("a.rs", format!("pub fn target_fn(a: u8) -> u8 {{\n{}    a\n}}\n", fill("    let body_line = 1;\n"))),
        ("a.py", format!("def target_fn(a):\n    \"\"\"Says hello.\"\"\"\n{}", fill("    body_line = 1\n"))),
        ("a.js", format!("export const target_fn = (a) => {{\n{}}};\n", fill("  body_line();\n"))),
        ("a.ts", format!("export function target_fn(a: string): void {{\n{}}}\n", fill("  body_line();\n"))),
        (
            "a.tsx",
            format!("export default function target_fn() {{\n{}  return <div/>;\n}}\n", fill("  body_line();\n")),
        ),
        ("a.go", format!("package a\n\nfunc target_fn(a int) int {{\n{}\treturn a\n}}\n", fill("\tbody_line()\n"))),
        (
            "A.java",
            format!("class A {{\n  int target_fn(int a) {{\n{}    return a;\n  }}\n}}\n", fill("    body_line();\n")),
        ),
        ("a.php", format!("<?php\nfunction target_fn($a) {{\n{}}}\n", fill("  body_line();\n"))),
        ("a.rb", format!("def target_fn(a)\n{}end\n", fill("  body_line\n"))),
        ("a.c", format!("int target_fn(int a) {{\n{}  return a;\n}}\n", fill("  body_line();\n"))),
        ("a.cpp", format!("int A::target_fn(int a) {{\n{}  return a;\n}}\n", fill("  body_line();\n"))),
        ("a.kt", format!("fun target_fn(a: Int): Int {{\n{}  return a\n}}\n", fill("  body_line()\n"))),
        ("a.vue", format!("<script>\nfunction target_fn(a) {{\n{}}}\n</script>\n", fill("  body_line();\n"))),
    ];
    let mut wrong = Vec::new();
    for (path, content) in &cases {
        let dir = repo(&[(path, content)]);
        for preset in 2..=4 {
            let md = run(&dir, preset).markdown;
            if !md.contains("target_fn") || md.contains("body_line") {
                wrong.push(format!("{path} at preset {preset}:\n{md}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n---\n"));
}

#[test]
fn a_script_wrapped_in_one_callback_is_not_reduced_to_nothing() {
    let js = format!(
        "document.addEventListener('DOMContentLoaded', () => {{\n  function openMenu() {{\n{}  }}\n  function closeMenu() {{ return 1; }}\n}});\n",
        "    step();\n".repeat(30)
    );
    let dir = repo(&[("app.js", &js)]);
    for preset in 2..=4 {
        let md = run(&dir, preset).markdown;
        assert!(md.contains("openMenu") && md.contains("closeMenu"), "preset {preset}:\n{md}");
        assert!(!md.contains("step()"), "preset {preset}:\n{md}");
    }
}

// ─── Found by running the benchmark on real repositories ────────────────────

#[test]
fn a_stronger_preset_is_never_larger_for_any_kind_of_file() {
    let rst = "Title\n=====\n\nFirst paragraph.\n\nSecond paragraph, more words here.\n\nSection\n-------\n\nText of the section.\n\nMore text in it.\n".repeat(8);
    let prose = "Only plain prose without a single heading.\n\n".repeat(30);
    let express = (0..20)
        .map(|i| format!("app.method{i} = function method{i}(req, res) {{\n{}}};\n\n", "  step();\n".repeat(15)))
        .collect::<String>();
    let css = ":root { --a: 1px; }\n.x { color: red; }\n".repeat(40);
    let yaml = "# comment\nkey: value\n".repeat(60);
    let json = format!("[{}]", vec!["{\"id\": 1, \"name\": \"a\"}"; 400].join(","));
    for (path, content) in [
        ("docs/a.rst", &rst),
        ("docs/b.txt", &prose),
        ("lib/application.js", &express),
        ("a.css", &css),
        ("a.yml", &yaml),
        ("a.json", &json),
        ("src/a.ts", &long_ts()),
    ] {
        let dir = repo(&[(path, content)]);
        let sizes: Vec<usize> = (1..=4).map(|p| run(&dir, p).stats.file_details[0].tokens).collect();
        assert!(sizes.windows(2).all(|w| w[1] <= w[0]), "{path}: {sizes:?}");
        assert!(sizes[3] < sizes[0], "{path}: ultra saves nothing, {sizes:?}");
    }
}

#[test]
fn functions_assigned_to_properties_appear_in_the_outline() {
    let js = format!("app.listen = function listen(port) {{\n{}}};\n", "  step();\n".repeat(15));
    let dir = repo(&[("lib/application.js", &js)]);
    assert!(run(&dir, 4).markdown.contains("1: app.listen = function listen(port)"));
}

#[test]
fn a_few_huge_files_do_not_crowd_out_the_small_ones() {
    let huge: String =
        (0..400).map(|i| format!("export function flag_number_{i}(a: string) {{ return a; }}\n")).collect();
    let mut files: Vec<(String, String)> = (0..6).map(|i| (format!("src/huge{i}.ts"), huge.clone())).collect();
    files
        .extend((0..40).map(|i| (format!("src/part{i}.ts"), format!("export function part{i}() {{ return {i}; }}\n"))));
    let refs: Vec<(&str, &str)> = files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let dir = repo(&refs);
    let mut c = config(&dir, 2);
    c.target_tokens = Some(8_000);
    let stats = generate_with_stats(c).unwrap().stats;
    let small = stats.file_details.iter().filter(|f| f.path.contains("part")).count();
    assert_eq!(small, 40);
}
