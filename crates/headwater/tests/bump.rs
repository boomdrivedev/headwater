//! The binary's bump, each in a scratch git repository of its own whose
//! committed watch list pins acme-cli, reaching no network: parameters out
//! of their form are refused, and a dependency whose declaration spells no
//! move is named, each with no commit. None of those checkouts names a
//! dependency channel, so each asks no lookup; one whose mise.toml pins
//! sluice, held to timber's `stable`, asks a listener of the test's own
//! for the channel's head.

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

/// A scratch repository whose one commit holds mise.toml pinning sluice at
/// 0.97.2 and the binding that holds sluice to timber's `stable`.
fn sluice_checkout() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    git(path, &["init", "-q"]);
    git(path, &["config", "user.name", "headwater's tests"]);
    git(path, &["config", "user.email", "tests@headwater.invalid"]);
    git(path, &["config", "commit.gpgsign", "false"]);
    std::fs::write(
        path.join("mise.toml"),
        "[tools]\n\"github:boomdrivedev/sluice\" = \"0.97.2\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(path.join(".config")).unwrap();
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

/// The parameters name sluice 0.98.0, and `stable` was moved back to
/// 0.97.5 after the capture: the bump moves nothing, names the head, exits
/// 1 and commits nothing.
#[test]
fn dependency_channel_bump_binary_names_a_move_off_its_channels_head() {
    let dir = sluice_checkout();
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
        .arg(dir.path())
        .arg(&file)
        .env("HEADWATER_TIMBER_ADDRESS", timber_at_0_97_5())
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "not moved pkg:github/boomdrivedev/sluice 0.98.0: its dependency channel, timber stable, has its head at 0.97.5, not 0.98.0\n\
         headwater bump: 0 moved, 0 met, 1 not moved, 0 with a step by hand\n"
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(commits(dir.path()), "1");
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
}
