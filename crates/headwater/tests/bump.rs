//! The binary's bump, each in a scratch git repository of its own whose
//! committed watch list pins acme-cli, reaching no network: parameters out
//! of their form are refused, and a dependency whose declaration spells no
//! move is named, each with no commit. None of those checkouts names a
//! dependency channel, so each asks no lookup; each that pins sluice, held
//! to timber's `stable`, asks a listener of the test's own for the
//! channel's head.

use std::io::{Read, Write};
use std::net::TcpListener;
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
    dir
}

/// A listener on the host that answers each request for sluice's status
/// with its `stable` channel at 0.97.5, as timber's serving process does;
/// its address.
fn timber_at_0_97_5() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let status = serde_json::json!({"answer": "ok", "value": {"channels": {"answer": "ok", "value": {"channels": [
        {"channel": {"component": null, "name": "stable"},
         "at": {"answer": "ok", "value": {"state": "at", "read": "source",
                "head": {"to": {"version": "0.97.5", "index": "sha256:1"}, "at": 1795000000}, "chain": []}},
         "notes": []}
    ]}}}});
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let asked = String::from_utf8_lossy(&request[..read]);
            assert!(
                asked.starts_with("GET /boomdrivedev/sluice/status.json "),
                "{asked}"
            );
            let _ = write!(
                stream,
                "HTTP/1.0 200 OK\r\nContent-Type: application/json\r\n\r\n{status}"
            );
        }
    });
    address
}

/// The binary's bump of the checkout at `repo`, asked to move sluice to
/// 0.98.0, with `stable`'s head at 0.97.5.
fn bump_sluice(repo: &Path) -> Output {
    let params = tempfile::tempdir().unwrap();
    let file = params.path().join("params");
    std::fs::write(
        &file,
        r#"[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0", "host-steps": "none"}]"#,
    )
    .unwrap();
    Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("bump")
        .arg("--repo")
        .arg(repo)
        .arg(&file)
        .env("HEADWATER_TIMBER_ADDRESS", timber_at_0_97_5())
        .output()
        .unwrap()
}

/// The checkout pins sluice at 0.98.0, and `stable` was moved back to
/// 0.97.5: the bump meets the pin, moves nothing back, exits 4 and commits
/// nothing.
#[test]
fn timber_at_once_binary_moves_nothing_back() {
    let dir = sluice_checkout(
        "mise.toml",
        "[tools]\n\"github:boomdrivedev/sluice\" = \"0.98.0\"\n",
    );
    let out = bump_sluice(dir.path());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "met pkg:github/boomdrivedev/sluice: the checkout pins 0.98.0\n\
         headwater bump: 0 moved, 1 met, 0 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(4));
    assert_eq!(commits(dir.path()), "1");
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
}

/// A watch list pins sluice at 0.97.2, and spells no move: the bump names
/// sluice not moved at `stable`'s head, 0.97.5, which it would move to, and
/// not at 0.98.0, which the parameters name.
#[test]
fn timber_at_once_binary_names_the_head_it_would_move_to() {
    let dir = sluice_checkout(
        ".config/headwater-watch.toml",
        "[[entry]]\nname = \"sluice\"\npurl = \"pkg:github/boomdrivedev/sluice\"\npin = \"0.97.2\"\n",
    );
    let out = bump_sluice(dir.path());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "not moved pkg:github/boomdrivedev/sluice 0.97.5: its declaration .config/headwater-watch.toml#/entry/sluice spells no move\n\
         headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(commits(dir.path()), "1");
}
