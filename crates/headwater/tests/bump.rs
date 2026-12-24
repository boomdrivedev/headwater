//! The binary's bump, each in a scratch git repository of its own whose
//! committed watch list pins acme-cli, reaching no network: parameters out
//! of their form are refused, and a dependency whose declaration spells no
//! move is named, each with no commit. None of those checkouts names a
//! dependency channel, so each asks no lookup; each that pins sluice, held
//! to timber's `stable`, asks a serving process of the test's own.

use std::path::Path;
use std::process::{Command, Output};

mod support;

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

/// A scratch repository whose one commit holds `file`, which pins sluice,
/// at `text`, and the binding that holds sluice to timber's `stable`.
fn sluice_checkout(file: &str, text: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.name", "headwater's tests"]);
    git(path, &["config", "user.email", "tests@headwater.invalid"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    std::fs::create_dir_all(path.join(".config")).unwrap();
    std::fs::write(path.join(file), text).unwrap();
    std::fs::write(
        path.join(".config/headwater.toml"),
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n",
    )
    .unwrap();
    git(path, &["add", "."]);
    git(path, &["commit", "-q", "-m", "chore: sluice on stable"]);
    git(
        path,
        &["remote", "add", "origin", "https://github.com/acme/web.git"],
    );
    dir
}

/// The binary's bump of the checkout at `repo`, asked to move sluice to
/// 0.98.0 and naming no drive, on a host whose drive `d1` keeps acme/web,
/// the checkout's repository, with `stable` moved to each of `moves` in
/// turn; and the drive of each question timber was asked.
fn bump_sluice(repo: &Path, moves: &[&str]) -> (Output, Vec<String>) {
    let home = tempfile::tempdir().unwrap();
    let versions: Vec<(&str, &str)> = moves.iter().map(|version| (*version, "")).collect();
    let answer = support::stable_of("sluice", moves, &versions);
    let questions = support::serve(home.path(), answer);
    support::d1_keeps(home.path(), "acme/web");
    let params = tempfile::tempdir().unwrap();
    let file = params.path().join("params");
    std::fs::write(
        &file,
        r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0", "host-steps": "none"}]"#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("bump")
        .arg("--repo")
        .arg(repo)
        .arg(&file)
        .env("XDG_STATE_HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path())
        .env_remove("HEADWATER_DRIVE")
        .output()
        .unwrap();
    let drives = questions
        .try_iter()
        .map(|question| question["drive"].as_str().unwrap().to_string())
        .collect();
    (out, drives)
}

/// The checkout pins sluice at 0.98.0, and `stable` was moved back to
/// 0.97.5: the bump meets the pin, asks timber nothing, moves nothing back,
/// exits 4 and commits nothing.
#[test]
fn judged_version_binary_moves_nothing_back() {
    let dir = sluice_checkout(
        "mise.toml",
        "[tools]\n\"github:boomdrivedev/sluice\" = \"0.98.0\"\n",
    );
    let (out, drives) = bump_sluice(dir.path(), &["0.98.0", "0.97.5"]);
    assert_eq!(drives, Vec::<String>::new());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "met pkg:github/boomdrivedev/sluice: the checkout pins 0.98.0\n\
         nothing left to do: each version named is in the checkout already, or its channel has left it\n\
         headwater bump: 0 moved, 1 met, 0 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(commits(dir.path()), "1");
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
}

/// A checkout whose watch list, which spells no move, pins sluice at 0.97.2,
/// under the binding that holds sluice to timber's `stable`.
fn sluice_watched() -> tempfile::TempDir {
    sluice_checkout(
        ".config/headwater-watch.toml",
        "[[entry]]\nname = \"sluice\"\npurl = \"pkg:github/boomdrivedev/sluice\"\npin = \"0.97.2\"\n",
    )
}

/// `stable` is a major ahead: the bump names sluice not moved at 0.98.0,
/// which the parameters name and it would move to, and not at 1.0.0. timber
/// is asked about the drive that keeps the checkout's repository.
#[test]
fn judged_version_binary_moves_to_the_version_named() {
    let dir = sluice_watched();
    let (out, drives) = bump_sluice(dir.path(), &["0.98.0", "1.0.0"]);
    assert_eq!(drives, vec!["d1"]);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "not moved pkg:github/boomdrivedev/sluice 0.98.0: its declaration .config/headwater-watch.toml#/entry/sluice spells no move\n\
         headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(commits(dir.path()), "1");
}

/// The bump of sluice from 0.97.2 with `stable` moved to each of `moves`
/// says `words` of it, asks timber once, exits 4 and changes nothing.
fn nothing_left_for_sluice(moves: &[&str], words: &str) {
    let dir = sluice_watched();
    let (out, drives) = bump_sluice(dir.path(), moves);
    assert_eq!(drives, vec!["d1"]);
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "not moved pkg:github/boomdrivedev/sluice 0.98.0: its dependency channel, timber stable, {words}, so nothing is left to do for it\n\
             nothing left to do: each version named is in the checkout already, or its channel has left it\n\
             headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand\n"
        )
    );
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(commits(dir.path()), "1");
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
}

#[test]
fn nothing_left_binary_moved_back() {
    nothing_left_for_sluice(&["0.98.0", "0.97.5"], "moved back from 0.98.0 to 0.97.5");
}

#[test]
fn nothing_left_binary_moved_back_and_on() {
    nothing_left_for_sluice(
        &["0.98.0", "0.97.5", "0.98.1"],
        "moved back from 0.98.0 to 0.97.5, and its head is 0.98.1",
    );
}
