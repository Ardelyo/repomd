//! Runs the real binary the way a user or a script would.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn repomd(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_repomd")).args(args).current_dir(dir).output().unwrap()
}

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/user.ts"), "export function loadUser(id: string) {\n  return id;\n}\n").unwrap();
    dir
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn a_bare_path_generates_repo_md() {
    let dir = project();
    let out = repomd(dir.path(), &["."]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(fs::read_to_string(dir.path().join("repo.md")).unwrap().contains("loadUser"));
}

#[test]
fn the_generate_subcommand_still_works() {
    let dir = project();
    let out = repomd(dir.path(), &["generate", ".", "-p", "ultra", "-t", "30k", "-o", "x.md"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(dir.path().join("x.md").exists());
}

#[test]
fn a_misspelled_preset_is_rejected_instead_of_ignored() {
    let dir = project();
    let out = repomd(dir.path(), &["generate", "-p", "ulta"]);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("ultra"), "should suggest the right name");
    assert!(!dir.path().join("repo.md").exists());
}

#[test]
fn stdout_holds_only_the_document() {
    let dir = project();
    let out = repomd(dir.path(), &[".", "-o", "-"]);
    let stdout = text(&out.stdout);
    assert!(stdout.starts_with("<!-- repomd:output -->"), "{stdout}");
    assert!(stdout.contains("loadUser"));
    assert!(!dir.path().join("repo.md").exists());
}

#[test]
fn json_output_is_valid_and_dry_run_writes_nothing() {
    let dir = project();
    let out = repomd(dir.path(), &[".", "--json", "--dry-run"]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["files_included"], 1);
    assert!(json["output_file"].is_null());
    assert!(!dir.path().join("repo.md").exists());
}

#[test]
fn errors_go_to_stderr_with_a_failing_exit_code() {
    let dir = project();
    let out = repomd(dir.path(), &["does-not-exist"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("does-not-exist"));
}

#[test]
fn update_does_not_claim_to_have_updated_anything() {
    let dir = project();
    let out = text(&repomd(dir.path(), &["update"]).stdout);
    assert!(out.contains("cargo install"));
    assert!(!out.to_lowercase().contains("success"));
}
