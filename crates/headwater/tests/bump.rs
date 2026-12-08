//! The binary's bump, each in a scratch git repository of its own whose
//! committed watch list pins acme-cli, reaching no network: parameters out
//! of their form are refused, and a dependency whose declaration spells no
//! move is named, each with no commit.

use std::path::Path;
use std::process::{Command, Output};

const WATCH_LIST: &str = r#"[[entry]]
name = "acme-cli"
purl = "pkg:npm/acme-cli"
pin = "1.2.0"
"#;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// A scratch repository with a committer of its own, signing nothing,
/// whose one commit holds the watch list.
fn checkout() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.name", "headwater's tests"]);
    git(path, &["config", "user.email", "tests@headwater.invalid"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    std::fs::create_dir_all(path.join(".config")).unwrap();
    std::fs::write(path.join(".config/headwater-watch.toml"), WATCH_LIST).unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-q", "-m", "chore: the watch list"]);
    dir
}

/// The binary's bump of the checkout at `repo` with the parameters `text`,
/// written to a file beside it.
fn bump(repo: &Path, text: &str) -> Output {
    let params = tempfile::tempdir().unwrap();
    let file = params.path().join("params");
    std::fs::write(&file, text).unwrap();
    Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("bump")
        .arg("--repo")
        .arg(repo)
        .arg(&file)
        .output()
        .unwrap()
}

fn commits(dir: &Path) -> String {
    git(dir, &["rev-list", "--count", "HEAD"])
        .trim()
        .to_string()
}

#[test]
fn bump_binary_refuses_parameters_out_of_form() {
    let dir = checkout();
    let out = bump(dir.path(), "{}");
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "refused params: not a list of fact objects, one for each release\n\
         headwater bump: 0 moved, 0 met, 0 not moved, 0 with a step by hand\n"
    );
    assert_eq!(commits(dir.path()), "1");
}

#[test]
fn bump_binary_names_a_dependency_with_no_move() {
    let dir = checkout();
    let out = bump(
        dir.path(),
        r#"[{"identity": "pkg:npm/acme-cli", "version": "1.3.0"}]"#,
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "not moved pkg:npm/acme-cli 1.3.0: its declaration .config/headwater-watch.toml#/entry/acme-cli spells no move\n\
         headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand\n"
    );
    assert_eq!(commits(dir.path()), "1");
}
