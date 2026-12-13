//! `headwater check` over a checkout on disk: through the library, with
//! timber's status of flume and GitHub's recorded answers for schemas,
//! the text and the JSON it gives, the binding it refuses, and that it
//! writes nothing; and through the binary, its exit.

use std::path::Path;
use std::process::Command;

use headwater::check::{check, json, text, Lookups};
use headwater_lookups::seams::Recorded;
use headwater_lookups::timber::StatusSource;
use serde_json::Value;

const BEHIND: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";

/// flume at v0.32.0, which only flume's beta held; schemas on its branch
/// `stable` at a commit the branch's head descends from; and nixpkgs, on
/// no dependency channel.
fn lock() -> String {
    format!(
        r#"{{"nodes": {{
  "flume": {{"locked": {{"type": "github", "owner": "boomdrivedev", "repo": "flume", "rev": "5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f"}},
             "original": {{"type": "github", "owner": "boomdrivedev", "repo": "flume", "ref": "v0.32.0"}}}},
  "schemas": {{"locked": {{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "{BEHIND}"}},
               "original": {{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "ref": "stable"}}}},
  "nixpkgs": {{"original": {{"type": "github", "owner": "NixOS", "repo": "nixpkgs", "ref": "nixos-unstable"}}}},
  "root": {{"inputs": {{"flume": "flume", "schemas": "schemas", "nixpkgs": "nixpkgs"}}}}}},
  "root": "root", "version": 7}}"#
    )
}

const BINDING: &str = r#"[[timber]]
identities = ["pkg:github/boomdrivedev/flume"]
channel = "stable"

[[git]]
identities = ["pkg:github/boomdrivedev/schemas"]
branch = "stable"
"#;

/// A checkout whose git tracks `flake.lock` and the binding given.
fn checkout(binding: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    std::fs::write(path.join("flake.lock"), lock()).unwrap();
    std::fs::create_dir_all(path.join(".config")).unwrap();
    std::fs::write(path.join(".config/headwater.toml"), binding).unwrap();
    for args in [&["init", "-q"][..], &["add", "."][..]] {
        let status = Command::new("git")
            .arg("-C")
            .arg(path)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }
    dir
}

/// timber's status of flume: its `stable` promoted to 0.31.0 and then
/// 0.31.2, its `beta` empty.
struct FlumeOnTimber;

impl StatusSource for FlumeOnTimber {
    fn status(&self, owner: &str, name: &str) -> Result<Value, String> {
        assert_eq!((owner, name), ("boomdrivedev", "flume"));
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../headwater-lookups/tests/answers/timber-status-chain.json"
        );
        Ok(serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap())
    }
}

/// timber, never asked.
struct NoTimber;

impl StatusSource for NoTimber {
    fn status(&self, owner: &str, name: &str) -> Result<Value, String> {
        panic!("timber was asked of {owner}/{name}")
    }
}

/// The lookups' answers recorded under headwater-lookups' `tests/answers`.
fn answers() -> Recorded {
    Recorded::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../headwater-lookups/tests/answers"
    ))
}

#[test]
fn dependency_channel_check_text_gives_each_pin_and_the_counts() {
    let dir = checkout(BINDING);
    let recorded = answers();
    let checked = check(
        dir.path(),
        Lookups {
            timber: FlumeOnTimber,
            run: &recorded,
        },
    )
    .unwrap();
    assert_eq!(
        text(&checked),
        format!(
            "flume 0.32.0 at flake.lock#/nodes/flume, timber stable: refused: flume's stable never held 0.32.0; its head is 0.31.2\n\
             schemas commit {BEHIND} at flake.lock#/nodes/schemas, branch stable: held\n\
             1 held, 1 refused, 0 unreached; 1 dependency with no dependency channel\n"
        )
    );
    assert!(!checked.passed());
}

#[test]
fn dependency_channel_check_json_holds_what_the_text_gives() {
    let dir = checkout(BINDING);
    let recorded = answers();
    let checked = check(
        dir.path(),
        Lookups {
            timber: FlumeOnTimber,
            run: &recorded,
        },
    )
    .unwrap();
    let document: Value = serde_json::from_str(&json(&checked)).unwrap();
    let flume = &document["pins"][0];
    assert_eq!(flume["identity"], "pkg:github/boomdrivedev/flume");
    assert_eq!(flume["label"], "flume");
    assert_eq!(flume["location"], "flake.lock#/nodes/flume");
    assert_eq!(flume["pin"]["known"], "0.32.0");
    assert_eq!(flume["channel"]["kind"], "timber");
    assert_eq!(flume["channel"]["channel"], "stable");
    assert_eq!(flume["verdict"], "refused");
    assert_eq!(
        flume["why"],
        "flume's stable never held 0.32.0; its head is 0.31.2"
    );
    let schemas = &document["pins"][1];
    assert_eq!(schemas["revision"], BEHIND);
    assert_eq!(schemas["channel"]["kind"], "git");
    assert_eq!(schemas["channel"]["branch"], "stable");
    assert_eq!(schemas["verdict"], "held");
    assert_eq!(document["unread"], serde_json::json!([]));
    assert_eq!(
        document["counts"],
        serde_json::json!({"held": 1, "refused": 1, "unreached": 0, "no_channel": 1})
    );
}

#[test]
fn dependency_channel_check_refuses_a_binding_it_cannot_read() {
    let dir = checkout("[binding]\nrelease_lookups = [\"timbr\"]\n");
    let recorded = answers();
    let refused = check(
        dir.path(),
        Lookups {
            timber: NoTimber,
            run: &recorded,
        },
    )
    .unwrap_err();
    assert!(refused.contains("timbr"), "{refused}");
    assert!(recorded.ran().is_empty());
}

/// A pin that `devenv.lock` records at a commit only `beta` holds is
/// refused by `stable`, and the check fails.
#[test]
fn branch_pin_check_refuses_a_devenv_revision_only_beta_held() {
    const BETA_ONLY: &str = "9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5";
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    std::fs::write(
        path.join("devenv.yaml"),
        format!("inputs:\n  schemas:\n    url: github:boomdrivedev/schemas/{BETA_ONLY}\n    flake: false\n"),
    )
    .unwrap();
    std::fs::write(
        path.join("devenv.lock"),
        format!(
            r#"{{"nodes": {{
  "schemas": {{"locked": {{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "{BETA_ONLY}"}},
               "original": {{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "{BETA_ONLY}"}}}},
  "root": {{"inputs": {{"schemas": "schemas"}}}}}},
  "root": "root", "version": 7}}"#
        ),
    )
    .unwrap();
    std::fs::create_dir_all(path.join(".config")).unwrap();
    std::fs::write(
        path.join(".config/headwater.toml"),
        "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n",
    )
    .unwrap();
    for args in [&["init", "-q"][..], &["add", "."][..]] {
        let status = Command::new("git")
            .arg("-C")
            .arg(path)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }
    let recorded = answers();
    let checked = check(
        path,
        Lookups {
            timber: NoTimber,
            run: &recorded,
        },
    )
    .unwrap();
    let document: Value = serde_json::from_str(&json(&checked)).unwrap();
    let schemas = &document["pins"][0];
    assert_eq!(schemas["location"], "devenv.lock#/nodes/schemas");
    assert_eq!(schemas["revision"], BETA_ONLY);
    assert_eq!(schemas["verdict"], "refused");
    let why = schemas["why"].as_str().unwrap();
    assert!(
        why.starts_with(&format!(
            "{BETA_ONLY} is not on boomdrivedev/schemas stable"
        )),
        "{why}"
    );
    assert!(!checked.passed());
}

/// What git finds in the checkout, tracked, untracked and ignored.
fn status(dir: &Path) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["status", "--porcelain", "--ignored"])
        .output()
        .unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap()
}

/// The check leaves the checkout's files as they were, and makes no
/// folder where headwater keeps its state and its notes.
#[test]
fn dependency_channel_check_writes_nothing() {
    let dir = checkout(BINDING);
    let state = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    std::env::set_var("XDG_STATE_HOME", state.path());
    std::env::set_var("XDG_DATA_HOME", data.path());
    let before = status(dir.path());
    let recorded = answers();
    check(
        dir.path(),
        Lookups {
            timber: FlumeOnTimber,
            run: &recorded,
        },
    )
    .unwrap();
    assert_eq!(status(dir.path()), before);
    for home in [state.path(), data.path()] {
        assert_eq!(std::fs::read_dir(home).unwrap().count(), 0, "{home:?}");
    }
}

/// The binary's check of the checkout at `repo`, with timber's address at
/// one nothing answers and a path that holds git alone, so neither timber
/// nor `gh` can be asked.
fn binary(repo: &Path) -> std::process::Output {
    let bin = tempfile::tempdir().unwrap();
    let git = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    std::os::unix::fs::symlink(git.trim(), bin.path().join("git")).unwrap();
    Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["check", "--repo"])
        .arg(repo)
        .env("PATH", bin.path())
        .env("HEADWATER_TIMBER_ADDRESS", "127.0.0.1:9")
        .output()
        .unwrap()
}

#[test]
fn check_binary_refuses_a_misspelt_binding() {
    let dir = checkout("[binding]\nrelease_lookups = [\"timbr\"]\n");
    let out = binary(dir.path());
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("timbr"), "{stderr}");
    assert!(out.stdout.is_empty());
}

#[test]
fn check_binary_passes_a_checkout_with_no_dependency_channel() {
    let dir = checkout("");
    let out = binary(dir.path());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        stdout,
        "0 held, 0 refused, 0 unreached; 3 dependencies with no dependency channel\n"
    );
}
