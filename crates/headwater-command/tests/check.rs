//! `headwater check` over a checkout on disk: through the library, with
//! timber's answer about flume and GitHub's recorded answers for schemas,
//! the text and the JSON it gives, the declarations it could not read, the
//! binding it refuses, and that it writes nothing; and through the binary,
//! its exit.

use std::path::Path;
use std::process::Command;

use headwater_command::check::{check, json, text, Lookups};
use headwater_command::scan::TimberDrive;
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

/// The line the reason of a flake input of type `tarball` named `name`
/// ends with.
fn tarball_reason(name: &str) -> String {
    format!("the input {name} is of type tarball, and only an input the lock records on GitHub, or a tool's archive at its release's address, has an identity (C.2)")
}

/// The line the reason of a devenv input of type `tarball` named `name`
/// ends with: devenv reads no tool's archive.
fn devenv_tarball_reason(name: &str) -> String {
    format!("the input {name} is of type tarball, and only an input the lock records on GitHub has an identity (C.2)")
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
            format!("devenv.lock#/nodes/rex (devenv): outside the check's scope: tarball {REX_STABLE} names no repository the binding names: {}", devenv_tarball_reason("rex")),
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
