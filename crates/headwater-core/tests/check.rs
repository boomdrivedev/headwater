//! `headwater check`'s judgement over readings built here and the answers
//! their dependency channels gave: each pin of each declaration of every
//! dependency that has a dependency channel is held, refused or
//! unreached, a dependency with none is counted and asked nothing, and a
//! declaration that could not be read fails the check where an address it
//! gives names a repository the binding names, or where it gives none the
//! check can parse, and is listed outside the check's scope otherwise.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::check::{asks, judge, Asked, Check, Scope, UnreadCheck, Verdict};
use headwater_core::config::DependencyChannel;
use headwater_core::declaration::{Declaration, Dependency, Deps, Input, Pin, Unread};
use headwater_core::reading::DESCRIPTIONS;
use headwater_core::seams::{BranchAnswer, ChannelAnswered, ChannelAnswers, ChannelHeld};
use headwater_core::{Config, Identity, Reading, RepositoryState, TagScheme};

const BINDING: &str = r#"
[[timber]]
identities = ["pkg:github/boomdrivedev/flume", "pkg:github/boomdrivedev/sluice"]
channel = "stable"

[[git]]
identities = ["pkg:github/boomdrivedev/schemas"]
branch = "stable"
"#;

const SCHEMAS_HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";
const BEHIND: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
const DIVERGED: &str = "9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5";

fn declared(location: &str, label: &str, pin: Pin, revision: Option<&str>) -> Declaration {
    Declaration {
        description: "fixture".into(),
        location: location.into(),
        says: String::new(),
        pin,
        label: Some(label.into()),
        tag_scheme: Some(TagScheme::default()),
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: revision.map(str::to_string),
    }
}

fn known(version: &str) -> Pin {
    Pin::Known(version.into())
}

fn on_github(repo: &str, declarations: Vec<Declaration>) -> Dependency {
    Dependency {
        identity: Identity::github("boomdrivedev", repo),
        declarations,
    }
}

fn reading(binding: &str, dependencies: Vec<Dependency>, unread: Vec<Unread>) -> Reading {
    Reading {
        state: RepositoryState {
            path: PathBuf::from("/work/consumer"),
            commit: Some("4f2e9c1".into()),
            changes: false,
        },
        deps: Deps {
            dependencies,
            unread,
        },
        config: Config::parse(binding).unwrap(),
        descriptions: vec!["fixture".into()],
    }
}

fn stable() -> DependencyChannel {
    DependencyChannel::Timber {
        channel: "stable".into(),
        component: None,
    }
}

fn branch() -> DependencyChannel {
    DependencyChannel::Git {
        branch: "stable".into(),
    }
}

/// flume's `stable`, moved to 0.31.0 and then 0.31.2, and schemas'
/// `stable` at its head, which descends from `BEHIND` and not from
/// `DIVERGED`.
fn answers() -> ChannelAnswers {
    let mut channels = BTreeMap::new();
    channels.insert(
        (Identity::github("boomdrivedev", "flume"), stable()),
        Ok(ChannelAnswered::Timber(ChannelHeld {
            head: Some("0.31.2".into()),
            versions: vec!["0.31.0".into(), "0.31.2".into()],
            ..ChannelHeld::default()
        })),
    );
    channels.insert(
        (Identity::github("boomdrivedev", "schemas"), branch()),
        Ok(ChannelAnswered::Branch(BranchAnswer {
            head: SCHEMAS_HEAD.into(),
            commits: BTreeMap::from([
                (BEHIND.to_string(), Ok(true)),
                (DIVERGED.to_string(), Ok(false)),
            ]),
        })),
    );
    ChannelAnswers { channels }
}

fn only(check: &Check) -> &Verdict {
    assert_eq!(check.pins.len(), 1, "{:?}", check.pins);
    &check.pins[0].verdict
}

#[test]
fn dependency_channel_a_version_only_beta_held_is_refused_naming_the_head() {
    let reading = reading(
        BINDING,
        vec![on_github(
            "flume",
            vec![declared(
                "flake.lock#/nodes/flume",
                "flume",
                known("0.32.0"),
                None,
            )],
        )],
        vec![],
    );
    let check = judge(&reading, &answers());
    let Verdict::Refused(why) = only(&check) else {
        panic!("not refused: {:?}", check.pins)
    };
    assert_eq!(why, "flume's stable never held 0.32.0; its head is 0.31.2");
    assert!(!check.passed());
    assert_eq!(check.counts.refused, 1);
}

#[test]
fn dependency_channel_a_version_the_channel_left_is_held() {
    let reading = reading(
        BINDING,
        vec![on_github(
            "flume",
            vec![declared(
                "flake.lock#/nodes/flume",
                "flume",
                known("0.31.0"),
                None,
            )],
        )],
        vec![],
    );
    let check = judge(&reading, &answers());
    assert_eq!(only(&check), &Verdict::Held);
    assert!(check.passed());
}

#[test]
fn dependency_channel_a_commit_behind_the_head_is_held() {
    let reading = reading(
        BINDING,
        vec![on_github(
            "schemas",
            vec![declared(
                "flake.lock#/nodes/schemas",
                "schemas",
                Pin::Unknown("the ref stable spells no version".into()),
                Some(BEHIND),
            )],
        )],
        vec![],
    );
    assert_eq!(
        asks(&reading),
        vec![Asked {
            identity: Identity::github("boomdrivedev", "schemas"),
            channel: branch(),
            commit: Some(BEHIND.into()),
        }]
    );
    let check = judge(&reading, &answers());
    assert_eq!(only(&check), &Verdict::Held);
}

#[test]
fn dependency_channel_a_commit_off_the_line_is_refused() {
    let reading = reading(
        BINDING,
        vec![on_github(
            "schemas",
            vec![declared(
                "flake.lock#/nodes/schemas",
                "schemas",
                Pin::Unknown("the ref stable spells no version".into()),
                Some(DIVERGED),
            )],
        )],
        vec![],
    );
    let check = judge(&reading, &answers());
    let Verdict::Refused(why) = only(&check) else {
        panic!("not refused: {:?}", check.pins)
    };
    assert_eq!(
        why,
        &format!("{DIVERGED} is not on boomdrivedev/schemas stable, whose head is {SCHEMAS_HEAD}")
    );
}

/// sluice at the ref `main`, for timber's `stable`, gives no version to
/// ask about: it is refused, and timber is asked nothing of it.
#[test]
fn dependency_channel_an_unknown_pin_on_a_timber_channel_is_refused() {
    let reading = reading(
        BINDING,
        vec![on_github(
            "sluice",
            vec![declared(
                "flake.lock#/nodes/sluice",
                "sluice",
                Pin::Unknown("the ref main spells no version".into()),
                Some("5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f"),
            )],
        )],
        vec![],
    );
    assert!(asks(&reading).is_empty());
    let check = judge(&reading, &ChannelAnswers::default());
    let Verdict::Refused(why) = only(&check) else {
        panic!("not refused: {:?}", check.pins)
    };
    assert!(why.contains("pin is unknown"), "{why}");
    assert!(why.contains("main"), "{why}");
}

#[test]
fn dependency_channel_a_commit_not_recorded_is_refused() {
    let reading = reading(
        BINDING,
        vec![on_github(
            "schemas",
            vec![declared(
                "flake.lock#/nodes/schemas",
                "schemas",
                Pin::Unknown("the ref stable spells no version".into()),
                None,
            )],
        )],
        vec![],
    );
    assert!(asks(&reading).is_empty());
    let check = judge(&reading, &ChannelAnswers::default());
    let Verdict::Refused(why) = only(&check) else {
        panic!("not refused: {:?}", check.pins)
    };
    assert!(why.contains("records no commit"), "{why}");
}

#[test]
fn dependency_channel_an_unreached_channel_fails_the_pin() {
    let reading = reading(
        BINDING,
        vec![on_github(
            "flume",
            vec![declared(
                "flake.lock#/nodes/flume",
                "flume",
                known("0.31.2"),
                None,
            )],
        )],
        vec![],
    );
    let down = "timber's serving process at /state/timber/drive-store.sock did not answer: connection refused; `timber status --page` in a checkout of boomdrivedev/flume starts it";
    let answers = ChannelAnswers {
        channels: BTreeMap::from([(
            (Identity::github("boomdrivedev", "flume"), stable()),
            Err(down.to_string()),
        )]),
    };
    let check = judge(&reading, &answers);
    assert_eq!(only(&check), &Verdict::Unreached(down.to_string()));
    assert!(!check.passed());
    assert_eq!(check.counts.unreached, 1);
}

/// lodash, which no entry names, is asked of no channel and counted.
#[test]
fn dependency_channel_a_dependency_with_no_channel_is_counted_and_not_asked() {
    let reading = reading(
        BINDING,
        vec![Dependency {
            identity: Identity::parse("pkg:npm/lodash").unwrap(),
            declarations: vec![declared(
                "package-lock.json#/packages/node_modules/lodash",
                "lodash",
                known("4.17.21"),
                None,
            )],
        }],
        vec![],
    );
    assert!(asks(&reading).is_empty());
    let check = judge(&reading, &ChannelAnswers::default());
    assert!(check.pins.is_empty());
    assert_eq!(check.counts.no_channel, 1);
    assert!(check.passed());
}

/// flume at 0.31.2 in `flake.lock` and at 0.31.0 in `mise.toml` is two
/// pins, each held by `stable` and each given with its location.
#[test]
fn dependency_channel_each_declaration_is_its_own_pin() {
    let reading = reading(
        BINDING,
        vec![on_github(
            "flume",
            vec![
                declared("flake.lock#/nodes/flume", "flume", known("0.31.2"), None),
                declared("mise.toml#/tools/flume", "flume", known("0.31.0"), None),
            ],
        )],
        vec![],
    );
    assert_eq!(asks(&reading).len(), 2);
    let check = judge(&reading, &answers());
    let pins: Vec<(&str, &Verdict)> = check
        .pins
        .iter()
        .map(|p| (p.location.as_str(), &p.verdict))
        .collect();
    assert_eq!(
        pins,
        vec![
            ("flake.lock#/nodes/flume", &Verdict::Held),
            ("mise.toml#/tools/flume", &Verdict::Held),
        ]
    );
    assert_eq!(check.counts.held, 2);
}

/// timber's `stable` for each of boomdrivedev's repositories.
const BOOMDRIVEDEV: &str = r#"
[[timber]]
prefixes = ["pkg:github/boomdrivedev/"]
channel = "stable"
"#;

/// boomdrive-cloud's closed binary for one system: an archive on timber's
/// registry, which the flake description reads as an input of type
/// `tarball`.
const BOOMDRIVE_ARCHIVE: &str = "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/v1.4.0/boomdrive-aarch64-darwin.tar.gz";

fn unread(description: &str, location: &str, reason: &str, input: Option<Input>) -> Unread {
    Unread {
        description: description.into(),
        location: location.into(),
        reason: reason.into(),
        input,
    }
}

/// The root input `name` of `flake.lock`, of type `tarball` at `url`.
fn tarball(name: &str, url: &str) -> Unread {
    unread(
        "nix-flake",
        &format!("flake.lock#/nodes/{name}"),
        &format!("the input {name} is of type tarball, and only an input the lock records on GitHub, or a tool's archive at its release's address, has an identity (C.2)"),
        Some(Input::new("tarball", url)),
    )
}

/// `Cargo.toml#/dependencies/serde`, unread since `Cargo.lock` does not
/// parse, which gives no input.
fn serde_unread() -> Unread {
    unread(
        "cargo",
        "Cargo.toml#/dependencies/serde",
        "the lock Cargo.lock does not parse: expected `=`, found newline",
        None,
    )
}

/// flume at 0.31.0, which its `stable` held.
fn flume_held() -> Dependency {
    on_github(
        "flume",
        vec![declared(
            "flake.lock#/nodes/flume",
            "flume",
            known("0.31.0"),
            None,
        )],
    )
}

/// The scope of each unread declaration of `check`, by its location.
fn scopes(check: &Check) -> Vec<(&str, &Scope)> {
    check
        .unread
        .iter()
        .map(|unread| (unread.location.as_str(), &unread.scope))
        .collect()
}

fn bound(repository: &str) -> Scope {
    Scope::Bound {
        repository: repository.into(),
    }
}

#[test]
fn repository_scope_an_archive_whose_address_names_a_bound_repository_fails() {
    let reading = reading(
        BOOMDRIVEDEV,
        vec![flume_held()],
        vec![tarball("boomdrive-aarch64-darwin", BOOMDRIVE_ARCHIVE)],
    );
    let check = judge(&reading, &answers());
    assert_eq!(
        check.unread,
        vec![UnreadCheck {
            description: "nix-flake".into(),
            location: "flake.lock#/nodes/boomdrive-aarch64-darwin".into(),
            reason: "the input boomdrive-aarch64-darwin is of type tarball, and only an input the lock records on GitHub, or a tool's archive at its release's address, has an identity (C.2)".into(),
            input: Some(Input::new("tarball", BOOMDRIVE_ARCHIVE)),
            scope: bound("boomdrivedev/boomdrive-cloud"),
            fails: true,
        }]
    );
    assert_eq!(check.counts.held, 1);
    assert_eq!(check.counts.unread, 1);
    assert!(!check.passed());
}

#[test]
fn repository_scope_an_archive_outside_the_binding_passes() {
    let binding =
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/flume\"]\nchannel = \"stable\"\n";
    let reading = reading(
        binding,
        vec![flume_held()],
        vec![tarball("boomdrive-aarch64-darwin", BOOMDRIVE_ARCHIVE)],
    );
    let check = judge(&reading, &answers());
    assert_eq!(
        scopes(&check),
        vec![(
            "flake.lock#/nodes/boomdrive-aarch64-darwin",
            &Scope::Outside
        )]
    );
    assert!(!check.unread[0].fails);
    assert_eq!(check.counts.unread, 0);
    assert!(check.passed());
}

/// crew's `pendingyou` and Boomdrive's `rex` in `flake.lock`, and flume's
/// `rex` in `devenv.lock`, as their locks record them.
#[test]
fn repository_scope_third_parties_tarballs_are_outside_and_pass() {
    let mut rex_in_devenv = tarball(
        "rex",
        "https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz",
    );
    rex_in_devenv.description = "devenv".into();
    rex_in_devenv.location = "devenv.lock#/nodes/rex".into();
    rex_in_devenv.reason = "the input rex is of type tarball, and only an input the lock records on GitHub, or a tool's archive at its release's address, has an identity (C.2)".into();
    let reading = reading(
        BOOMDRIVEDEV,
        vec![flume_held()],
        vec![
            tarball(
                "pendingyou",
                "https://registry.npmjs.org/pendingyou/-/pendingyou-0.41.0.tgz",
            ),
            tarball(
                "rex",
                "https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz",
            ),
            rex_in_devenv,
        ],
    );
    let check = judge(&reading, &answers());
    assert_eq!(
        scopes(&check),
        vec![
            ("flake.lock#/nodes/pendingyou", &Scope::Outside),
            ("flake.lock#/nodes/rex", &Scope::Outside),
            ("devenv.lock#/nodes/rex", &Scope::Outside),
        ]
    );
    assert!(check.unread.iter().all(|unread| !unread.fails));
    assert!(check
        .unread
        .iter()
        .all(|unread| unread.input.as_ref().is_some_and(|i| i.kind == "tarball")));
    assert_eq!(check.counts.unread, 0);
    assert!(check.passed());
}

#[test]
fn repository_scope_an_address_that_cannot_be_parsed_fails() {
    let reading = reading(
        BOOMDRIVEDEV,
        vec![flume_held()],
        vec![tarball("odd", "odd-archive")],
    );
    let check = judge(&reading, &answers());
    assert_eq!(
        scopes(&check),
        vec![("flake.lock#/nodes/odd", &Scope::Unparsed)]
    );
    assert!(check.unread[0].fails);
    assert_eq!(check.counts.unread, 1);
    assert!(!check.passed());
}

#[test]
fn repository_scope_an_indirect_input_resolved_to_a_bound_repository_fails() {
    let binding =
        "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n";
    let reading = reading(
        binding,
        vec![],
        vec![unread(
            "nix-flake",
            "flake.lock#/nodes/schemas",
            "the input schemas is of type indirect, and only an input the lock records on GitHub, or a tool's archive at its release's address, has an identity (C.2)",
            Some(Input {
                kind: "indirect".into(),
                address: "flake:schemas".into(),
                locked: Some(format!("github:boomdrivedev/schemas/{BEHIND}")),
            }),
        )],
    );
    let check = judge(&reading, &ChannelAnswers::default());
    assert_eq!(
        scopes(&check),
        vec![("flake.lock#/nodes/schemas", &bound("boomdrivedev/schemas"))]
    );
    assert!(!check.passed());
}

#[test]
fn repository_scope_a_git_dependency_on_another_host_is_outside() {
    let reading = reading(
        BOOMDRIVEDEV,
        vec![],
        vec![unread(
            "cargo",
            "Cargo.toml#/dependencies/a",
            "a names the git repository https://gitlab.com/acme/a.git on gitlab.com, and only one on GitHub has an identity (C.2)",
            Some(Input::new("git", "https://gitlab.com/acme/a.git")),
        )],
    );
    let check = judge(&reading, &ChannelAnswers::default());
    assert_eq!(
        scopes(&check),
        vec![("Cargo.toml#/dependencies/a", &Scope::Outside)]
    );
    assert!(check.passed());
}

/// A file of each description that does not parse, and the tiers
/// declaration's, give no address, so each fails, whatever the binding
/// names.
#[test]
fn repository_scope_an_unread_with_no_address_fails() {
    let mut unreads: Vec<Unread> = DESCRIPTIONS
        .iter()
        .map(|(profile, _)| unread(profile, profile, "it does not parse", None))
        .collect();
    unreads.push(unread(
        "tiers declaration",
        ".config/headwater.toml",
        "it does not parse",
        None,
    ));
    unreads.push(serde_unread());
    for binding in [BOOMDRIVEDEV, ""] {
        let reading = reading(binding, vec![], unreads.clone());
        let check = judge(&reading, &ChannelAnswers::default());
        assert!(
            check
                .unread
                .iter()
                .all(|unread| unread.fails && unread.scope == Scope::Unparsed),
            "{:?}",
            check.unread
        );
        assert_eq!(check.counts.unread, DESCRIPTIONS.len() + 2);
        assert!(!check.passed());
    }
}

/// A `[[timber]]` entry of a crate names no repository, so an archive's
/// address names none the binding names.
#[test]
fn repository_scope_a_crate_binding_names_no_repository() {
    let binding = "[[timber]]\nidentities = [\"pkg:cargo/weir\"]\nchannel = \"stable\"\n";
    let reading = reading(
        binding,
        vec![],
        vec![tarball("boomdrive-aarch64-darwin", BOOMDRIVE_ARCHIVE)],
    );
    let check = judge(&reading, &ChannelAnswers::default());
    assert_eq!(
        scopes(&check),
        vec![(
            "flake.lock#/nodes/boomdrive-aarch64-darwin",
            &Scope::Outside
        )]
    );
    assert!(check.passed());
}

#[test]
fn repository_scope_every_pin_held_and_a_file_with_no_address_fails() {
    let reading = reading(
        BOOMDRIVEDEV,
        vec![flume_held()],
        vec![unread(
            "npm",
            "package.json",
            "package.json does not parse: expected value at line 1 column 1",
            None,
        )],
    );
    let check = judge(&reading, &answers());
    assert_eq!(only(&check), &Verdict::Held);
    assert_eq!(scopes(&check), vec![("package.json", &Scope::Unparsed)]);
    assert_eq!(check.counts.held, 1);
    assert_eq!(check.counts.unread, 1);
    assert!(!check.passed());
}

/// The address on timber's registry of flume's archive for `system` at
/// `tag`.
fn flume_archive(tag: &str, system: &str) -> String {
    format!("https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/{tag}/flume-{system}.tar.gz")
}

/// The flake description's reading of a `flake.lock` that pins flume's
/// source by the input `flume` at `v0.56.0`, and its archive inputs for
/// `aarch64-darwin`, `aarch64-linux` and `x86_64-linux` at the tags of
/// `archives`, beside a `flake.nix` that gives each address, under the
/// binding that names flume for timber's `stable`.
fn flume_and_its_archives(archives: [&str; 3]) -> Reading {
    let systems = ["aarch64-darwin", "aarch64-linux", "x86_64-linux"];
    let mut nodes = serde_json::json!({
        "flume": {
            "locked": {"type": "github", "owner": "boomdrivedev", "repo": "flume", "rev": BEHIND},
            "original": {"type": "github", "owner": "boomdrivedev", "repo": "flume", "ref": "v0.56.0"}
        },
        "root": {"inputs": {"flume": "flume"}}
    });
    let mut nix =
        String::from("{\n  inputs = {\n    flume.url = \"github:boomdrivedev/flume/v0.56.0\";\n");
    for (system, tag) in systems.into_iter().zip(archives) {
        let name = format!("flume-{system}");
        let url = flume_archive(tag, system);
        nodes[&name] = serde_json::json!({
            "flake": false,
            "locked": {"narHash": "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", "type": "tarball", "url": url},
            "original": {"type": "tarball", "url": url}
        });
        nodes["root"]["inputs"][&name] = serde_json::Value::String(name.clone());
        nix.push_str(&format!(
            "    {name} = {{\n      url = \"{url}\";\n      flake = false;\n    }};\n"
        ));
    }
    nix.push_str("  };\n}\n");
    let lock = serde_json::json!({"nodes": nodes, "root": "root", "version": 7}).to_string();
    let deps = headwater_core::flake::read(&headwater_core::Files::inline([
        ("flake.lock", lock.as_str()),
        ("flake.nix", nix.as_str()),
    ]))
    .unwrap();
    assert!(deps.unread.is_empty(), "{:?}", deps.unread);
    reading(BINDING, deps.dependencies, deps.unread)
}

/// flume's `stable`, moved to 0.56.0, its head.
fn stable_at_0_56_0() -> ChannelAnswers {
    ChannelAnswers {
        channels: BTreeMap::from([(
            (Identity::github("boomdrivedev", "flume"), stable()),
            Ok(ChannelAnswered::Timber(ChannelHeld {
                head: Some("0.56.0".into()),
                versions: vec!["0.56.0".into()],
                ..ChannelHeld::default()
            })),
        )]),
    }
}

#[test]
fn archive_input_check_holds_flumes_four_pins_by_stable() {
    let reading = flume_and_its_archives(["v0.56.0"; 3]);
    assert_eq!(reading.deps.dependencies.len(), 1);
    let check = judge(&reading, &stable_at_0_56_0());
    let pins: Vec<(&str, &Verdict)> = check
        .pins
        .iter()
        .map(|p| (p.location.as_str(), &p.verdict))
        .collect();
    assert_eq!(
        pins,
        vec![
            ("flake.lock#/nodes/flume", &Verdict::Held),
            ("flake.lock#/nodes/flume-aarch64-darwin", &Verdict::Held),
            ("flake.lock#/nodes/flume-aarch64-linux", &Verdict::Held),
            ("flake.lock#/nodes/flume-x86_64-linux", &Verdict::Held),
        ]
    );
    assert!(check.pins.iter().all(|p| p.channel == stable()));
    assert_eq!(check.counts.held, 4);
    assert!(check.passed());
}

#[test]
fn archive_input_check_refuses_an_archive_only_beta_held() {
    let reading = flume_and_its_archives(["v0.56.0", "v0.57.0", "v0.56.0"]);
    let check = judge(&reading, &stable_at_0_56_0());
    let refused: Vec<(&str, &Verdict)> = check
        .pins
        .iter()
        .filter(|p| p.verdict != Verdict::Held)
        .map(|p| (p.location.as_str(), &p.verdict))
        .collect();
    assert_eq!(
        refused,
        vec![(
            "flake.lock#/nodes/flume-aarch64-linux",
            &Verdict::Refused(
                "flume-aarch64-linux's stable never held 0.57.0; its head is 0.56.0".into()
            )
        )]
    );
    assert_eq!(check.counts.held, 3);
    assert_eq!(check.counts.refused, 1);
    assert!(!check.passed());
}

/// A flake that takes cli's file for `x86_64-linux` from its GitHub release
/// at `v1.3.0`, read under `binding`.
fn cli_at_1_3_0(binding: &str) -> Reading {
    let url = "https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz";
    let lock = serde_json::json!({
        "nodes": {
            "cli-x86_64-linux": {
                "flake": false,
                "original": {"type": "tarball", "url": url}
            },
            "root": {"inputs": {"cli-x86_64-linux": "cli-x86_64-linux"}}
        },
        "root": "root",
        "version": 7
    })
    .to_string();
    let files = headwater_core::Files::inline([("flake.lock", lock.as_str())]);
    let deps = headwater_core::flake::read(&files).unwrap();
    reading(binding, deps.dependencies, deps.unread)
}

const CLI_ON_STABLE: &str =
    "[[timber]]\nidentities = [\"pkg:github/acme/cli\"]\nchannel = \"stable\"\n";

#[test]
fn release_file_never_held_is_refused() {
    let held = ChannelHeld {
        head: Some("1.2.3".into()),
        versions: vec!["1.2.3".into()],
        ..ChannelHeld::default()
    };
    let answers = ChannelAnswers {
        channels: BTreeMap::from([(
            (Identity::github("acme", "cli"), stable()),
            Ok(ChannelAnswered::Timber(held)),
        )]),
    };
    let check = judge(&cli_at_1_3_0(CLI_ON_STABLE), &answers);
    assert_eq!(
        only(&check),
        &Verdict::Refused("cli-x86_64-linux's stable never held 1.3.0; its head is 1.2.3".into())
    );
    assert_eq!(check.pins[0].location, "flake.lock#/nodes/cli-x86_64-linux");
    assert!(!check.passed());
}

#[test]
fn release_file_with_no_channel_is_not_asked_about() {
    let reading = cli_at_1_3_0("");
    assert!(asks(&reading).is_empty());
    let check = judge(&reading, &ChannelAnswers::default());
    assert!(check.pins.is_empty() && check.unread.is_empty());
    assert_eq!(check.counts.no_channel, 1);
    assert!(check.passed());
}
