//! `headwater check` over a checkout on disk: through the library, with
//! timber's answer about flume and GitHub's recorded answers for schemas,
//! the text and the JSON it gives, the declarations it could not read, the
//! binding it refuses, and that it writes nothing; and through the binary,
//! its exit.

use std::path::Path;
use std::process::Command;

use headwater_command::check::{check, check_with_base, json, text, Lookups};
use headwater_command::scan::TimberDrive;
use headwater_core::check::Check;
use headwater_lookups::seams::Recorded;
use headwater_lookups::timber::VersionsSource;
use serde_json::Value;

mod support;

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
    checkout_of(&[("flake.lock", &lock())], binding)
}

/// A checkout whose git tracks the files given and the binding given.
fn checkout_of(files: &[(&str, &str)], binding: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    for (name, text) in files {
        std::fs::write(path.join(name), text).unwrap();
    }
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

/// timber's answer about flume: its `stable` moved to 0.31.0 and then
/// 0.31.2, its `beta` to 0.32.0.
struct FlumeOnTimber;

impl VersionsSource for FlumeOnTimber {
    fn versions(&self, drive: &str, owner: &str, name: &str) -> Result<Value, String> {
        assert_eq!((drive, owner, name), ("d1", "boomdrivedev", "flume"));
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../headwater-lookups/tests/answers/timber-versions-chain.json"
        );
        Ok(serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap())
    }
}

/// timber, never asked.
struct NoTimber;

impl VersionsSource for NoTimber {
    fn versions(&self, _: &str, owner: &str, name: &str) -> Result<Value, String> {
        panic!("timber was asked of {owner}/{name}")
    }
}

/// The drive that timber is asked about.
fn on_d1() -> TimberDrive {
    Box::new(|_| Ok("d1".to_string()))
}

/// The drive of a check that asks timber nothing, which is never taken.
fn no_drive() -> TimberDrive {
    Box::new(|repository| panic!("timber's drive was taken for {repository:?}"))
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
            drive: on_d1(),
            run: &recorded,
        },
    )
    .unwrap();
    assert_eq!(
        text(&checked),
        format!(
            "flume 0.32.0 at flake.lock#/nodes/flume, timber stable: refused: flume's stable never held 0.32.0; its head is 0.31.2\n\
             schemas commit {BEHIND} at flake.lock#/nodes/schemas, branch stable: held\n\
             1 held, 1 refused, 0 unreached, 0 unread; 1 dependency with no dependency channel\n"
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
            drive: on_d1(),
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
        serde_json::json!({"held": 1, "refused": 1, "unreached": 0, "unread": 0, "no_channel": 1})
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
            drive: no_drive(),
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
            drive: no_drive(),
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
            drive: on_d1(),
            run: &recorded,
        },
    )
    .unwrap();
    assert_eq!(status(dir.path()), before);
    for home in [state.path(), data.path()] {
        assert_eq!(std::fs::read_dir(home).unwrap().count(), 0, "{home:?}");
    }
}

/// The binary's check of the checkout at `repo` with `args`, every folder
/// of the asker's home under `home`, no drive named by the environment, and
/// a path that holds git alone, so `gh` cannot be asked.
fn binary_in(home: &Path, repo: &Path, args: &[&str]) -> std::process::Output {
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
    Command::new(support::program())
        .args(["check", "--repo"])
        .arg(repo)
        .args(args)
        .env("PATH", bin.path())
        .env("HOME", home)
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env_remove("HEADWATER_DRIVE")
        .output()
        .unwrap()
}

/// The binary's check of the checkout at `repo` on a host with no
/// `host.toml`, where nothing answers on timber's socket.
fn binary(repo: &Path) -> std::process::Output {
    binary_in(tempfile::tempdir().unwrap().path(), repo, &[])
}

/// A checkout of acme/web that pins flume at v0.31.2, on timber's `stable`.
fn web_on_flume() -> tempfile::TempDir {
    let lock = r#"{"nodes": {
      "flume": {"original": {"type": "github", "owner": "boomdrivedev", "repo": "flume", "ref": "v0.31.2"}},
      "root": {"inputs": {"flume": "flume"}}}, "root": "root", "version": 7}"#;
    let dir = checkout_of(&[("flake.lock", lock)], BOOMDRIVEDEV_ON_TIMBER);
    let status = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .args(["remote", "add", "origin", "git@github.com:acme/web.git"])
        .status()
        .unwrap();
    assert!(status.success());
    dir
}

/// The check of acme/web, which the host's drive `d1` keeps, with `args`:
/// it holds flume, having asked timber once, about `drive`.
fn asks_about(drive: &str, args: &[&str]) {
    let (dir, home) = (web_on_flume(), tempfile::tempdir().unwrap());
    support::d1_keeps(&home.path().join("config"), "acme/web");
    let answer = support::stable_of("flume", &["0.31.2"], &[("0.31.2", "")]);
    let questions = support::serve(&home.path().join("state"), answer);
    let out = binary_in(home.path(), dir.path(), args);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(stdout.starts_with("flume 0.31.2 at "), "{stdout}");
    assert_eq!(
        questions.try_iter().collect::<Vec<_>>(),
        vec![serde_json::json!({"question": "versions", "drive": drive,
            "repository": {"owner": "boomdrivedev", "name": "flume"}})]
    );
}

#[test]
fn judged_version_check_asks_the_repositorys_drive() {
    asks_about("d1", &[]);
}

#[test]
fn judged_version_check_drive_flag() {
    asks_about("d2", &["--drive", "d2"]);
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
        "0 held, 0 refused, 0 unreached, 0 unread; 3 dependencies with no dependency channel\n"
    );
}

/// schemas on its branch `stable` at a commit the branch's head descends
/// from, and nixpkgs, on no dependency channel.
fn schemas_lock() -> String {
    format!(
        r#"{{"nodes": {{
  "schemas": {{"locked": {{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "{BEHIND}"}},
               "original": {{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "ref": "stable"}}}},
  "nixpkgs": {{"original": {{"type": "github", "owner": "NixOS", "repo": "nixpkgs", "ref": "nixos-unstable"}}}},
  "root": {{"inputs": {{"schemas": "schemas", "nixpkgs": "nixpkgs"}}}}}},
  "root": "root", "version": 7}}"#
    )
}

/// The branch `stable` of each of boomdrivedev's repositories.
const BOOMDRIVEDEV_ON_STABLE: &str = r#"[[git]]
prefixes = ["pkg:github/boomdrivedev/"]
branch = "stable"
"#;

/// timber's `stable` for each of boomdrivedev's repositories.
const BOOMDRIVEDEV_ON_TIMBER: &str = r#"[[timber]]
prefixes = ["pkg:github/boomdrivedev/"]
channel = "stable"
"#;

const CARGO_TOML: &str =
    "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\n";

/// A `Cargo.lock` that does not parse.
const BROKEN_CARGO_LOCK: &str = "version = 4\n\n[[package]]\nname\n";

const SERDE_UNREAD: &str =
    "Cargo.toml#/dependencies/serde (cargo): unread: the lock Cargo.lock does not parse: ";

#[test]
fn unread_scope_check_text_names_an_unread_cargo_declaration() {
    let dir = checkout_of(
        &[
            ("flake.lock", &schemas_lock()),
            ("Cargo.toml", CARGO_TOML),
            ("Cargo.lock", BROKEN_CARGO_LOCK),
        ],
        BOOMDRIVEDEV_ON_STABLE,
    );
    let recorded = answers();
    let checked = check(
        dir.path(),
        Lookups {
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
        },
    )
    .unwrap();
    let text = text(&checked);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert_eq!(
        lines[0],
        format!("schemas commit {BEHIND} at flake.lock#/nodes/schemas, branch stable: held")
    );
    assert!(lines[1].starts_with(SERDE_UNREAD), "{text}");
    assert!(lines[1].len() > SERDE_UNREAD.len(), "{text}");
    assert_eq!(
        lines[2],
        "1 held, 0 refused, 0 unreached, 1 unread; 1 dependency with no dependency channel"
    );
    assert!(!checked.passed());
}

/// A Nix lock whose root holds each input given, of type `tarball` at
/// its address, as Nix records an input with `flake = false`.
fn tarballs(inputs: &[(&str, &str)]) -> String {
    let mut nodes = serde_json::Map::new();
    let mut root = serde_json::Map::new();
    for (name, url) in inputs {
        nodes.insert(
            name.to_string(),
            serde_json::json!({
                "flake": false,
                "locked": {"type": "tarball", "url": url, "narHash": "sha256-AAAA"},
                "original": {"type": "tarball", "url": url}
            }),
        );
        root.insert(name.to_string(), Value::String(name.to_string()));
    }
    nodes.insert("root".into(), serde_json::json!({"inputs": root}));
    serde_json::json!({"nodes": nodes, "root": "root", "version": 7}).to_string()
}

const PENDINGYOU: &str = "https://registry.npmjs.org/pendingyou/-/pendingyou-0.41.0.tgz";
const REX_PREVIEW: &str = "https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz";
const REX_STABLE: &str = "https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz";
const BOOMDRIVE_ARCHIVE: &str = "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/v1.4.0/boomdrive-aarch64-darwin.tar.gz";

/// The line the reason of a flake or devenv input of type `tarball` named `name`
/// ends with.
fn tarball_reason(name: &str) -> String {
    format!("the input {name} is of type tarball, and only an input the lock records on GitHub, or a tool's archive at its release's address, has an identity (C.2)")
}

#[test]
fn repository_scope_check_text_lists_a_tarball_outside() {
    let dir = checkout_of(
        &[("flake.lock", &tarballs(&[("rex", REX_PREVIEW)]))],
        BOOMDRIVEDEV_ON_TIMBER,
    );
    let checked = check(
        dir.path(),
        Lookups {
            timber: NoTimber,
            drive: no_drive(),
            run: &answers(),
        },
    )
    .unwrap();
    assert_eq!(
        text(&checked),
        format!(
            "flake.lock#/nodes/rex (nix-flake): outside the check's scope: tarball {REX_PREVIEW} names no repository the binding names: {}\n\
             0 held, 0 refused, 0 unreached, 0 unread; 0 dependencies with no dependency channel\n",
            tarball_reason("rex")
        )
    );
    assert!(checked.passed());
}

#[test]
fn repository_scope_check_json_gives_each_unreads_input_and_scope() {
    let dir = checkout_of(
        &[
            ("flake.lock", &tarballs(&[("rex", REX_PREVIEW)])),
            ("Cargo.toml", CARGO_TOML),
            ("Cargo.lock", BROKEN_CARGO_LOCK),
        ],
        BOOMDRIVEDEV_ON_STABLE,
    );
    let checked = check(
        dir.path(),
        Lookups {
            timber: NoTimber,
            drive: no_drive(),
            run: &answers(),
        },
    )
    .unwrap();
    let document: Value = serde_json::from_str(&json(&checked)).unwrap();
    let unread = document["unread"].as_array().unwrap();
    assert_eq!(unread.len(), 2, "{unread:?}");
    assert_eq!(
        unread[0],
        serde_json::json!({
            "description": "nix-flake",
            "location": "flake.lock#/nodes/rex",
            "reason": tarball_reason("rex"),
            "type": "tarball",
            "address": REX_PREVIEW,
            "scope": "outside",
            "fails": false
        })
    );
    assert_eq!(unread[1]["description"], "cargo");
    assert_eq!(unread[1]["location"], "Cargo.toml#/dependencies/serde");
    assert!(unread[1]["reason"]
        .as_str()
        .unwrap()
        .starts_with("the lock Cargo.lock does not parse: "));
    assert_eq!(unread[1]["scope"], "unparsed");
    assert_eq!(unread[1]["fails"], true);
    assert!(unread[1].get("address").is_none(), "{unread:?}");
    assert_eq!(
        document["counts"],
        serde_json::json!({"held": 0, "refused": 0, "unreached": 0, "unread": 1, "no_channel": 0})
    );
}

#[test]
fn unread_scope_check_binary_exits_1_on_an_unread_declaration_in_its_scope() {
    let dir = checkout_of(
        &[
            ("Cargo.toml", CARGO_TOML),
            ("Cargo.lock", BROKEN_CARGO_LOCK),
        ],
        BOOMDRIVEDEV_ON_TIMBER,
    );
    let out = binary(dir.path());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2, "{stdout}");
    assert!(lines[0].starts_with(SERDE_UNREAD), "{stdout}");
    assert_eq!(
        lines[1],
        "0 held, 0 refused, 0 unreached, 1 unread; 0 dependencies with no dependency channel"
    );
}

/// crew's `pendingyou` and Boomdrive's `rex` in `flake.lock`, and flume's
/// `rex` in `devenv.lock`, each outside the check's scope.
#[test]
fn repository_scope_check_binary_exits_0_on_third_parties_tarballs() {
    let dir = checkout_of(
        &[
            (
                "flake.lock",
                &tarballs(&[("pendingyou", PENDINGYOU), ("rex", REX_PREVIEW)]),
            ),
            ("devenv.lock", &tarballs(&[("rex", REX_STABLE)])),
        ],
        BOOMDRIVEDEV_ON_TIMBER,
    );
    let out = binary(dir.path());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines,
        vec![
            format!("flake.lock#/nodes/pendingyou (nix-flake): outside the check's scope: tarball {PENDINGYOU} names no repository the binding names: {}", tarball_reason("pendingyou")),
            format!("flake.lock#/nodes/rex (nix-flake): outside the check's scope: tarball {REX_PREVIEW} names no repository the binding names: {}", tarball_reason("rex")),
            format!("devenv.lock#/nodes/rex (devenv): outside the check's scope: tarball {REX_STABLE} names no repository the binding names: {}", tarball_reason("rex")),
            "0 held, 0 refused, 0 unreached, 0 unread; 0 dependencies with no dependency channel".to_string(),
        ]
    );
}

#[test]
fn repository_scope_check_binary_exits_1_on_a_bound_archive() {
    let dir = checkout_of(
        &[(
            "flake.lock",
            &tarballs(&[("boomdrive-aarch64-darwin", BOOMDRIVE_ARCHIVE)]),
        )],
        BOOMDRIVEDEV_ON_TIMBER,
    );
    let out = binary(dir.path());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        stdout,
        format!(
            "flake.lock#/nodes/boomdrive-aarch64-darwin (nix-flake): unread: tarball {BOOMDRIVE_ARCHIVE} names boomdrivedev/boomdrive-cloud: {}\n\
             0 held, 0 refused, 0 unreached, 1 unread; 0 dependencies with no dependency channel\n",
            tarball_reason("boomdrive-aarch64-darwin")
        )
    );
}

#[test]
fn repository_scope_check_binary_exits_1_on_an_address_it_cannot_parse() {
    let dir = checkout_of(
        &[("flake.lock", &tarballs(&[("odd", "odd-archive")]))],
        BOOMDRIVEDEV_ON_TIMBER,
    );
    let out = binary(dir.path());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        stdout,
        format!(
            "flake.lock#/nodes/odd (nix-flake): unread: tarball odd-archive cannot be parsed: {}\n\
             0 held, 0 refused, 0 unreached, 1 unread; 0 dependencies with no dependency channel\n",
            tarball_reason("odd")
        )
    );
}

/// timber, whose `stable` of sluice held 0.97.2 and is at 0.98.0, of which
/// timber could not read whether it holds a breaking change.
struct SluiceUnread;

impl VersionsSource for SluiceUnread {
    fn versions(&self, _: &str, _: &str, name: &str) -> Result<Value, String> {
        let versions = [("0.97.2", ""), ("0.98.0", "")];
        let answer = support::stable_of(name, &["0.97.2", "0.98.0"], &versions);
        let unread = support::unreadable("the word on sluice 0.98.0", "the store did not answer");
        Ok(support::saying(answer, "0.98.0", unread))
    }
}

/// The check of a checkout that pins sluice at `pin` on that `stable`.
fn sluice_checked(pin: &str) -> headwater_core::check::Check {
    let lock = format!(
        r#"{{"nodes": {{
  "sluice": {{"original": {{"type": "github", "owner": "boomdrivedev", "repo": "sluice", "ref": "v{pin}"}}}},
  "root": {{"inputs": {{"sluice": "sluice"}}}}}}, "root": "root", "version": 7}}"#
    );
    let dir = checkout_of(&[("flake.lock", &lock)], BOOMDRIVEDEV_ON_TIMBER);
    let recorded = answers();
    let lookups = Lookups {
        timber: SluiceUnread,
        drive: on_d1(),
        run: &recorded,
    };
    check(dir.path(), lookups).unwrap()
}

#[test]
fn breaking_unread_check_says_why_and_passes() {
    let checked = sluice_checked("0.97.2");
    assert!(checked.passed());
    let text = text(&checked);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].ends_with("timber stable: held"), "{text}");
    let why = lines[1].trim();
    assert!(why.starts_with("0.98.0 is not offered: "), "{text}");
    assert!(why.contains("the store did not answer"), "{text}");
    let document: Value = serde_json::from_str(&json(&checked)).unwrap();
    assert_eq!(document["pins"][0]["not_offered"], why);
    assert_eq!(document["pins"][0]["verdict"], "held");
}

#[test]
fn breaking_unread_check_says_nothing_at_the_head() {
    let checked = sluice_checked("0.98.0");
    assert_eq!(text(&checked).lines().count(), 2, "{}", text(&checked));
    let document: Value = serde_json::from_str(&json(&checked)).unwrap();
    assert_eq!(document["pins"][0].get("not_offered"), None);
}

/// Runs git in `dir`, as an identity of the test's own, and gives what it
/// prints.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// A checkout whose branch `main` commits the files and the binding given.
fn committed(files: &[(&str, &str)], binding: &str) -> tempfile::TempDir {
    let dir = checkout_of(files, binding);
    git(dir.path(), &["commit", "-q", "-m", "base"]);
    git(dir.path(), &["branch", "-M", "main"]);
    dir
}

/// Changes the tracked file `name` of the checkout, uncommitted.
fn change(dir: &tempfile::TempDir, name: &str, text: &str) {
    std::fs::write(dir.path().join(name), text).unwrap();
}

const SETTINGS: &str = ".config/headwater.toml";

/// A `flake.lock` with an input of each of boomdrivedev's repositories
/// given, at the ref given and locked at `BEHIND`.
fn inputs(refs: &[(&str, &str)]) -> String {
    let mut nodes = serde_json::Map::new();
    let mut root = serde_json::Map::new();
    for (name, at) in refs {
        nodes.insert(
            name.to_string(),
            serde_json::json!({
                "locked": {"type": "github", "owner": "boomdrivedev", "repo": name, "rev": BEHIND},
                "original": {"type": "github", "owner": "boomdrivedev", "repo": name, "ref": at}
            }),
        );
        root.insert(name.to_string(), Value::String(name.to_string()));
    }
    nodes.insert("root".into(), serde_json::json!({"inputs": root}));
    serde_json::json!({"nodes": nodes, "root": "root", "version": 7}).to_string()
}

/// timber's `stable` for each of boomdrivedev's repositories, and schemas'
/// branch `stable`.
fn family() -> String {
    format!("{BOOMDRIVEDEV_ON_TIMBER}\n[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n")
}

/// The settings that name flume for timber's `channel`.
fn flume_on(channel: &str) -> String {
    format!(
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/flume\"]\nchannel = \"{channel}\"\n"
    )
}

/// timber, whose `stable` of each repository held 0.31.0 and is at 0.31.2,
/// for the component given.
struct Stable(&'static str);

impl VersionsSource for Stable {
    fn versions(&self, _: &str, _: &str, name: &str) -> Result<Value, String> {
        let versions = [("0.31.0", ""), ("0.31.2", "")];
        let answer = support::stable_of(name, &["0.31.0", "0.31.2"], &versions).to_string();
        let component = format!("\"component\":\"{}\"", self.0);
        let answer = answer.replace("\"component\":\"repository\"", &component);
        Ok(serde_json::from_str(&answer).unwrap())
    }
}

/// The check of the checkout in `dir` against `main`, with timber's `stable`
/// for `component`.
fn against_main_of(dir: &tempfile::TempDir, component: &'static str) -> Check {
    let recorded = answers();
    let lookups = Lookups {
        timber: Stable(component),
        drive: on_d1(),
        run: &recorded,
    };
    check_with_base(dir.path(), "main", lookups).unwrap()
}

fn against_main(dir: &tempfile::TempDir) -> Check {
    against_main_of(dir, "repository")
}

/// The check's JSON, as a program reads it.
fn document(checked: &Check) -> Value {
    serde_json::from_str(&json(checked)).unwrap()
}

/// The binary's exit and its text for the checkout in `dir` against `main`,
/// where nothing answers on timber's socket.
fn binary_against_main(dir: &tempfile::TempDir) -> (Option<i32>, String) {
    let home = tempfile::tempdir().unwrap();
    let out = binary_in(home.path(), dir.path(), &["--base", "main"]);
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (
        out.status.code(),
        format!("{}{}", text(&out.stdout), text(&out.stderr)),
    )
}

#[test]
fn base_check_binary_exits_0_on_a_pin_both_sides_hold() {
    let lock = inputs(&[("flume", "v0.31.2")]);
    let dir = committed(&[("flake.lock", &lock)], BOOMDRIVEDEV_ON_TIMBER);
    let (exit, said) = binary_against_main(&dir);
    assert_eq!(exit, Some(0), "{said}");
    assert!(said.contains(": held by the base: unreached: "), "{said}");
}

#[test]
fn base_check_binary_exits_1_on_a_pin_that_moved() {
    let lock = inputs(&[("flume", "v0.31.0")]);
    let dir = committed(&[("flake.lock", &lock)], BOOMDRIVEDEV_ON_TIMBER);
    change(&dir, "flake.lock", &inputs(&[("flume", "v0.31.2")]));
    let (exit, said) = binary_against_main(&dir);
    assert_eq!(exit, Some(1), "{said}");
    assert!(said.contains(": moved from 0.31.0: unreached: "), "{said}");
}

#[test]
fn base_check_binary_exits_1_where_the_change_moves_the_channel() {
    let lock = inputs(&[("flume", "v0.31.2")]);
    let dir = committed(&[("flake.lock", &lock)], &flume_on("beta"));
    change(&dir, SETTINGS, &flume_on("stable"));
    let (exit, said) = binary_against_main(&dir);
    assert_eq!(exit, Some(1), "{said}");
    assert!(
        said.contains("from timber beta to timber stable: unreached: "),
        "{said}"
    );
}

#[test]
fn base_check_asks_nothing_where_the_base_cannot_be_read() {
    let dir = committed(&[("flake.lock", &lock())], BINDING);
    let blob = git(dir.path(), &["rev-parse", "HEAD:flake.lock"]);
    let recorded = answers();
    let refused = |revision: &str| {
        let lookups = Lookups {
            timber: NoTimber,
            drive: no_drive(),
            run: &recorded,
        };
        check_with_base(dir.path(), revision, lookups).unwrap_err()
    };
    let why = refused("no-such-branch");
    assert!(
        why.starts_with("the base no-such-branch cannot be read: "),
        "{why}"
    );
    let loose = format!(".git/objects/{}/{}", &blob[..2], blob[2..].trim());
    std::fs::remove_file(dir.path().join(loose)).unwrap();
    let why = refused("main");
    assert!(
        why.starts_with("the base main cannot be read: flake.lock: "),
        "{why}"
    );
    assert!(recorded.ran().is_empty());

    let home = tempfile::tempdir().unwrap();
    let out = binary_in(home.path(), dir.path(), &["--base", "no-such-branch"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no-such-branch"));
}

#[test]
fn base_check_same_refused_pin_on_both_sides_passes() {
    let lock = inputs(&[("flume", "v0.32.0")]);
    let dir = committed(&[("flake.lock", &lock)], BOOMDRIVEDEV_ON_TIMBER);
    let checked = against_main(&dir);
    assert!(checked.passed());
    let pin = &document(&checked)["pins"][0];
    assert_eq!(pin["verdict"], "refused");
    assert_eq!(pin["base"]["state"], "held_by_base");
}

#[test]
fn base_check_moved_to_another_refused_version_fails() {
    let lock = inputs(&[("flume", "v0.32.0")]);
    let dir = committed(&[("flake.lock", &lock)], BOOMDRIVEDEV_ON_TIMBER);
    change(&dir, "flake.lock", &inputs(&[("flume", "v0.33.0")]));
    let checked = against_main(&dir);
    assert!(!checked.passed());
    let pin = &document(&checked)["pins"][0];
    assert_eq!(pin["base"]["state"], "moved");
    assert_eq!(pin["base"]["from"]["pin"]["known"], "0.32.0");
}

#[test]
fn base_check_settings_changed_beside_the_pin_fails() {
    let lock = inputs(&[("flume", "v0.32.0")]);
    let dir = committed(&[("flake.lock", &lock)], &flume_on("beta"));
    change(&dir, SETTINGS, &flume_on("stable"));
    assert!(!against_main(&dir).passed());
    change(&dir, SETTINGS, "");
    let checked = against_main(&dir);
    assert_eq!(
        document(&checked)["base"]["channels"],
        serde_json::json!([{"identity": "pkg:github/boomdrivedev/flume",
            "from": {"kind": "timber", "channel": "beta"}, "to": null}])
    );
    assert!(!checked.passed());
}

#[test]
fn base_check_component_taken_out_still_refuses_its_archive() {
    let lock = tarballs(&[("boomdrive-aarch64-darwin", BOOMDRIVE_ARCHIVE)]);
    let dir = committed(
        &[("flake.lock", &lock)],
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/boomdrive-cloud\"]\nchannel = \"stable\"\ncomponent = \"boomdrive\"\n",
    );
    change(&dir, SETTINGS, "");
    let checked = against_main_of(&dir, "boomdrive");
    assert!(!checked.passed());
    let pin = &document(&checked)["pins"][0];
    assert_eq!(pin["identity"], "pkg:github/boomdrivedev/boomdrive-cloud");
    assert_eq!(pin["verdict"], "refused", "{pin}");
    assert_eq!(pin["base"]["settings"]["to"], Value::Null);
}

#[test]
fn base_check_description_taken_out_is_still_read() {
    let binds = |names: &str| {
        format!("[binding]\ndependency_descriptions = [{names}]\n\n{BOOMDRIVEDEV_ON_TIMBER}")
    };
    let lock = inputs(&[("flume", "v0.31.2")]);
    let dir = committed(&[("flake.lock", &lock)], &binds("\"nix-flake\", \"cargo\""));
    change(&dir, SETTINGS, &binds("\"cargo\""));
    change(&dir, "flake.lock", &inputs(&[("flume", "v0.32.0")]));
    let checked = against_main(&dir);
    assert!(!checked.passed());
    let document = document(&checked);
    assert_eq!(
        document["base"]["descriptions"],
        serde_json::json!(["nix-flake"])
    );
    assert_eq!(document["pins"][0]["base"]["state"], "moved");
    assert_eq!(document["pins"][0]["verdict"], "refused");
}

#[test]
fn base_check_lock_of_the_base_that_does_not_parse_makes_pins_new() {
    let dir = committed(&[("flake.lock", "{ not json")], BOOMDRIVEDEV_ON_TIMBER);
    change(&dir, "flake.lock", &inputs(&[("flume", "v0.32.0")]));
    let checked = against_main(&dir);
    assert!(!checked.passed());
    let document = document(&checked);
    assert_eq!(document["pins"][0]["base"]["state"], "new");
    assert_eq!(document["base"]["unread"][0]["location"], "flake.lock");
}

#[test]
fn base_check_writes_nothing() {
    let dir = committed(
        &[("flake.lock", &inputs(&[("flume", "v0.32.0")]))],
        BOOMDRIVEDEV_ON_TIMBER,
    );
    change(&dir, "flake.lock", &inputs(&[("flume", "v0.33.0")]));
    change(&dir, "untracked", "");
    let stands = || {
        (
            std::fs::read(dir.path().join(".git/index")).unwrap(),
            git(dir.path(), &["for-each-ref"]),
            git(
                dir.path(),
                &["--no-optional-locks", "status", "--porcelain"],
            ),
        )
    };
    let before = stands();
    let checked = against_main(&dir);
    assert_eq!(document(&checked)["pins"][0]["base"]["state"], "moved");
    assert_eq!(stands(), before);
}

/// flume's refused pin on both sides, sluice's moved to one its `stable`
/// never held, and schemas' new and held.
fn one_of_each_kind() -> tempfile::TempDir {
    let then = inputs(&[("flume", "v0.32.0"), ("sluice", "v0.31.2")]);
    let dir = committed(&[("flake.lock", &then)], &family());
    let now = [
        ("flume", "v0.32.0"),
        ("schemas", "stable"),
        ("sluice", "v0.33.0"),
    ];
    change(&dir, "flake.lock", &inputs(&now));
    dir
}

#[test]
fn base_json_gives_one_pin_of_each_kind() {
    let dir = one_of_each_kind();
    let document = document(&against_main(&dir));
    let commit = git(dir.path(), &["rev-parse", "main"]);
    assert_eq!(
        document["base"],
        serde_json::json!({"revision": "main", "commit": commit.trim(),
            "channels": [], "descriptions": [], "unread": []})
    );
    let stands: Vec<&Value> = (0..3).map(|n| &document["pins"][n]["base"]).collect();
    assert_eq!(
        stands,
        vec![
            &serde_json::json!({"state": "held_by_base", "fails": false}),
            &serde_json::json!({"state": "new", "fails": false}),
            &serde_json::json!({"state": "moved", "fails": true,
                "from": {"pin": {"known": "0.31.2"}, "revision": BEHIND}}),
        ]
    );
    assert_eq!(
        document["counts"],
        serde_json::json!({"held": 1, "refused": 2, "unreached": 0, "unread": 0,
            "no_channel": 0, "held_by_base": 1})
    );
}

#[test]
fn base_json_has_no_field_without_a_base() {
    let dir = one_of_each_kind();
    let recorded = answers();
    let lookups = Lookups {
        timber: Stable("repository"),
        drive: on_d1(),
        run: &recorded,
    };
    let document = document(&check(dir.path(), lookups).unwrap());
    assert!(document.get("base").is_none());
    for pin in document["pins"].as_array().unwrap() {
        assert!(pin.get("base").is_none(), "{pin}");
    }
    assert!(document["counts"].get("held_by_base").is_none());
}

#[test]
fn base_text_gives_the_three_parts_in_order() {
    let text = text(&against_main(&one_of_each_kind()));
    assert_eq!(
        text,
        format!(
            "sluice 0.33.0 at flake.lock#/nodes/sluice, timber stable: moved from 0.31.2: refused: sluice's stable never held 0.33.0; its head is 0.31.2\n\
             flume 0.32.0 at flake.lock#/nodes/flume, timber stable: held by the base: refused: flume's stable never held 0.32.0; its head is 0.31.2\n\
             schemas commit {BEHIND} at flake.lock#/nodes/schemas, branch stable: new: held\n\
             1 held, 2 refused, 0 unreached, 0 unread; 0 dependencies with no dependency channel; 1 refused or unreached pin is held by the base and fails nothing\n"
        )
    );
}

#[test]
fn base_text_names_each_change_of_the_settings() {
    let binds = |names: &str| format!("[binding]\ndependency_descriptions = [{names}]\n\n");
    let lock = inputs(&[("flume", "v0.32.0"), ("sluice", "v0.31.2")]);
    let sluice =
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n";
    let dir = committed(
        &[("flake.lock", &lock)],
        &format!(
            "{}{}{sluice}",
            binds("\"nix-flake\", \"cargo\""),
            flume_on("beta")
        ),
    );
    change(
        &dir,
        SETTINGS,
        &format!("{}{}", binds("\"cargo\""), flume_on("stable")),
    );
    let text = text(&against_main(&dir));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[..5],
        [
            "flume 0.32.0 at flake.lock#/nodes/flume, timber stable: new, since the change moves its channel from timber beta to timber stable: refused: flume's stable never held 0.32.0; its head is 0.31.2",
            "sluice 0.31.2 at flake.lock#/nodes/sluice, timber stable: new, since the change takes it out of .config/headwater.toml: held",
            ".config/headwater.toml: the change moves flume from timber beta to timber stable",
            ".config/headwater.toml: the change takes sluice out, which the base names for timber stable",
            ".config/headwater.toml: the change takes the dependency description nix-flake out, and the check still reads it",
        ]
    );
}

#[test]
fn base_text_names_a_lock_of_the_base_that_does_not_parse() {
    let dir = committed(&[("flake.lock", "{ not json")], "[[git]]\n");
    change(&dir, SETTINGS, BOOMDRIVEDEV_ON_TIMBER);
    change(&dir, "flake.lock", &inputs(&[("flume", "v0.31.2")]));
    let checked = against_main(&dir);
    assert!(checked.passed());
    let text = text(&checked);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].ends_with(": new: held"), "{text}");
    assert!(
        lines[1].starts_with(
            ".config/headwater.toml of the base: unread, so every pin counts as new: "
        ),
        "{text}"
    );
    assert!(
        lines[2].starts_with(
            "flake.lock of the base: unread, so a pin it may hold counts as new: the lock does not parse: "
        ),
        "{text}"
    );
}

/// schemas' held pin is read before sluice's refused one.
#[test]
fn base_text_gives_a_refused_pin_first_without_a_base() {
    let lock = inputs(&[("schemas", "stable"), ("sluice", "v0.33.0")]);
    let dir = checkout_of(&[("flake.lock", &lock)], &family());
    let recorded = answers();
    let lookups = Lookups {
        timber: Stable("repository"),
        drive: on_d1(),
        run: &recorded,
    };
    let text = text(&check(dir.path(), lookups).unwrap());
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("sluice 0.33.0 at "), "{text}");
    assert!(lines[1].starts_with("schemas commit "), "{text}");
}

/// One change that takes out a producer's entry and every pin of it leaves
/// nothing to judge: it passes, and neither timber, its drive nor GitHub is
/// asked. With one pin left, the producer is still held to its channel.
#[test]
fn leaving_check_with_every_pin_asks_nobody_and_passes() {
    let both = inputs(&[("flume", "v0.32.0")]);
    let mise = "[tools]\n\"github:boomdrivedev/flume\" = \"0.32.0\"\n";
    let files = [("flake.lock", both.as_str()), ("mise.toml", mise)];
    let dir = committed(&files, &flume_on("stable"));
    change(&dir, SETTINGS, "");
    change(&dir, "flake.lock", &inputs(&[]));
    let (exit, said) = binary_against_main(&dir);
    assert_eq!(exit, Some(1), "{said}");
    assert!(said.contains("move or take out the pin first"), "{said}");

    change(&dir, "mise.toml", "[tools]\n");
    let recorded = answers();
    let lookups = Lookups {
        timber: NoTimber,
        drive: no_drive(),
        run: &recorded,
    };
    let checked = check_with_base(dir.path(), "main", lookups).unwrap();
    assert!(checked.passed(), "{}", text(&checked));
    assert!(checked.pins.is_empty());
    assert!(recorded.ran().is_empty());
}

/// A checkout whose clone's default branch is `trunk`, with a branch
/// `bolt/x` beside it, whose settings name flume for timber's `channel` and
/// which pins nothing.
fn on_trunk(channel: &str) -> tempfile::TempDir {
    let dir = committed(&[("flake.lock", &inputs(&[]))], &flume_on(channel));
    git(dir.path(), &["branch", "-M", "trunk"]);
    git(dir.path(), &["branch", "bolt/x"]);
    dir
}

/// The binary's exit for the checkout in `dir` with `args`, and all it says.
fn landing(dir: &tempfile::TempDir, args: &[&str]) -> (Option<i32>, String) {
    let home = tempfile::tempdir().unwrap();
    let out = binary_in(home.path(), dir.path(), args);
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (
        out.status.code(),
        format!("{}{}", text(&out.stdout), text(&out.stderr)),
    )
}

#[test]
fn onto_check_refuses_a_bolts_channel_on_the_default_branch() {
    let dir = on_trunk("alpha/x");
    let refused = ".config/headwater.toml: refused: it names alpha/x, a bolt's channel, for pkg:github/boomdrivedev/flume, and trunk, the default branch, takes none: name a channel that trunk may follow, such as stable, and move each pin to a version that it held\n";
    for args in [
        &["--onto", "trunk"][..],
        &["--onto", "refs/heads/trunk"],
        &["--base", "trunk", "--onto", "trunk"],
    ] {
        let (exit, said) = landing(&dir, args);
        assert_eq!(exit, Some(1), "{said}");
        assert!(said.contains(refused), "{said}");
    }
    let (exit, said) = landing(&on_trunk("stable"), &["--onto", "trunk"]);
    assert_eq!(exit, Some(0), "{said}");
    assert!(!said.contains("bolt's channel"), "{said}");
}

#[test]
fn onto_check_names_a_bolts_channel_on_another_branch() {
    let (exit, said) = landing(&on_trunk("alpha/x"), &["--onto", "bolt/x"]);
    assert_eq!(exit, Some(0), "{said}");
    let named = ".config/headwater.toml: it names alpha/x, a bolt's channel, for pkg:github/boomdrivedev/flume, which bolt/x may take, and trunk, the default branch, may not\n";
    assert!(said.contains(named), "{said}");
}

/// Without the flag nothing is judged of a bolt's channel, and the check
/// says so; a file that names none has nothing to judge.
#[test]
fn onto_check_without_the_flag_says_that_it_did_not_judge() {
    let (exit, said) = landing(&on_trunk("alpha/x"), &[]);
    assert_eq!(exit, Some(0), "{said}");
    let not_judged = ".config/headwater.toml: not judged: it names alpha/x, a bolt's channel, for pkg:github/boomdrivedev/flume, which the default branch may not take; give the branch that the change lands on by --onto\n";
    assert!(said.contains(not_judged), "{said}");
    let (_, said) = landing(&on_trunk("stable"), &[]);
    assert!(!said.contains("not judged"), "{said}");
}

#[test]
fn onto_check_a_branch_that_cannot_be_told_is_an_error() {
    let dir = on_trunk("alpha/x");
    let (exit, said) = landing(&dir, &["--onto", "origin/trunk"]);
    assert_eq!(exit, Some(2), "{said}");
    let none = "the clone holds no branch origin/trunk";
    assert!(said.contains(none), "{said}");
    git(dir.path(), &["checkout", "-q", "--detach"]);
    let (exit, said) = landing(&dir, &["--onto", "trunk"]);
    assert_eq!(exit, Some(2), "{said}");
    let unread = "the default branch cannot be read: the clone's HEAD names no branch";
    assert!(said.contains(unread), "{said}");
}

#[test]
fn onto_check_json_says_what_was_judged() {
    let of = |channel: &str, args: &[&str]| {
        let (_, said) = landing(&on_trunk(channel), &[&["--json"], args].concat());
        serde_json::from_str::<Value>(&said).unwrap()["bolt_channels"].take()
    };
    let named =
        serde_json::json!([{"channel": "alpha/x", "of": ["pkg:github/boomdrivedev/flume"]}]);
    for (args, judged, fails) in [
        (&["--onto", "trunk"][..], "trunk", true),
        (&["--onto", "bolt/x"], "bolt/x", false),
    ] {
        let onto = serde_json::json!({"branch": judged, "default_branch": "trunk"});
        let expected = serde_json::json!({"named": named, "onto": onto, "fails": fails});
        assert_eq!(of("alpha/x", args), expected);
    }
    let expected = serde_json::json!({"named": named, "onto": null, "fails": false});
    assert_eq!(of("alpha/x", &[]), expected);
    assert_eq!(of("stable", &["--onto", "trunk"]), Value::Null);
}
