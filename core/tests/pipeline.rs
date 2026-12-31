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
            let marker: String = content[start..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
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
    assert!(
        sizes.windows(2).all(|w| w[1] < w[0]),
        "light, medium, aggressive, ultra gave {sizes:?}"
    );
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
    let dir = repo(&[
        ("src/a.py", "x = 1\n"),
        ("tests/test_a.py", "def test_marker_in_suite():\n    assert True\n"),
    ]);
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
    let dir = repo(&[
        ("データ/とても長いフォルダ名/とても長いファイル名です.csv", &long),
        ("src/a.py", "x = 'halo ☕'\n"),
    ]);
    for preset in 1..=4 {
        run(&dir, preset);
    }
    let mut tight = config(&dir, 1);
    tight.target_tokens = Some(1_500);
    generate_with_stats(tight).unwrap();
}

#[test]
fn a_missing_source_is_an_error_that_names_it() {
    let err = generate_with_stats(Config {
        source: Some("no/such/folder-xyz".into()),
        ..Config::default()
    })
    .unwrap_err();
    assert!(err.to_string().contains("no/such/folder-xyz"), "{err}");
}
