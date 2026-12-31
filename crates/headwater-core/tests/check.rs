//! `headwater check`'s judgement over readings built here and the answers
//! their dependency channels gave: each pin of each declaration of every
//! dependency that has a dependency channel is held, refused or
//! unreached, a dependency with none is counted and asked nothing, and a
//! declaration that could not be read fails the check where an address it
//! gives names a repository the binding names, or where it gives none the
//! check can parse, and is listed outside the check's scope otherwise.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::check::{
    asks, judge, judge_with_base, Asked, BaseUnread, ChannelChange, Check, PinBase, PinFrom,
    PinState, Scope, SettingsChange, UnreadCheck, Verdict,
};
use headwater_core::config::DependencyChannel;
use headwater_core::declaration::{Declaration, Dependency, Deps, Input, Pin, Unread};
use headwater_core::reading::DESCRIPTIONS;
use headwater_core::seams::{BranchAnswer, ChannelAnswered, ChannelAnswers, ChannelHeld};
use headwater_core::{Base, BaseSettings, Config, Identity, Reading, RepositoryState, TagScheme};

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

/// What the base held: `dependencies` and `unread`, under no settings.
fn base(dependencies: Vec<Dependency>, unread: Vec<Unread>) -> Base {
    Base {
        revision: "main".into(),
        commit: "7c1d0aa".into(),
        settings: BaseSettings::None,
        deps: Deps {
            dependencies,
            unread,
        },
        descriptions: vec!["nix-flake".into()],
    }
}

/// flume's input of `flake.lock` at `version`.
fn flume_at(version: &str) -> Dependency {
    on_github(
        "flume",
        vec![declared(
            "flake.lock#/nodes/flume",
            "flume",
            known(version),
            None,
        )],
    )
}

/// The check of a checkout that holds `now`, against a base that held
/// `then`, both under `BINDING`.
fn against(then: Vec<Dependency>, now: Vec<Dependency>) -> Check {
    judge_with_base(
        &reading(BINDING, now, vec![]),
        &base(then, vec![]),
        &answers(),
    )
}

/// How each pin of `check` stands to its base, in the reading's order.
fn stands(check: &Check) -> Vec<&PinBase> {
    check
        .pins
        .iter()
        .map(|pin| pin.base.as_ref().unwrap())
        .collect()
}

fn states(check: &Check) -> Vec<PinState> {
    stands(check).iter().map(|base| base.state).collect()
}

fn refused(verdict: &Verdict) -> bool {
    matches!(verdict, Verdict::Refused(_))
}

#[test]
fn base_same_refused_pin_passes_and_is_named() {
    let check = against(vec![flume_at("0.32.0")], vec![flume_at("0.32.0")]);
    assert!(refused(only(&check)));
    assert_eq!(states(&check), vec![PinState::HeldByBase]);
    assert!(!check.pins[0].fails());
    assert!(check.passed());
    assert_eq!(check.counts.refused, 1);
    assert_eq!(check.counts.held_by_base, Some(1));
}

#[test]
fn base_unreached_pin_on_both_sides_passes() {
    let check = judge_with_base(
        &reading(BINDING, vec![flume_at("0.31.2")], vec![]),
        &base(vec![flume_at("0.31.2")], vec![]),
        &ChannelAnswers::default(),
    );
    assert!(matches!(only(&check), Verdict::Unreached(_)));
    assert_eq!(states(&check), vec![PinState::HeldByBase]);
    assert!(check.passed());
    assert_eq!(check.counts.held_by_base, Some(1));
}

#[test]
fn base_pin_moved_to_another_refused_version_fails() {
    let check = against(vec![flume_at("0.32.0")], vec![flume_at("0.33.0")]);
    assert_eq!(
        stands(&check),
        vec![&PinBase {
            state: PinState::Moved,
            from: Some(PinFrom {
                pin: known("0.32.0"),
                revision: None
            }),
            settings: None,
            fails: true,
        }]
    );
    assert!(!check.passed());
    assert_eq!(check.counts.held_by_base, Some(0));
}

/// sluice at the ref `main`, whose pin is unknown, locked at `commit`.
fn sluice_at(commit: &str) -> Dependency {
    on_github(
        "sluice",
        vec![declared(
            "flake.lock#/nodes/sluice",
            "sluice",
            Pin::Unknown("the ref main spells no version".into()),
            Some(commit),
        )],
    )
}

#[test]
fn base_new_refused_pin_fails_beside_a_standing_one() {
    let check = against(
        vec![flume_at("0.32.0")],
        vec![flume_at("0.32.0"), sluice_at(BEHIND)],
    );
    assert_eq!(states(&check), vec![PinState::HeldByBase, PinState::New]);
    assert!(check.pins.iter().all(|pin| refused(&pin.verdict)));
    assert_eq!(
        check.pins.iter().map(|p| p.fails()).collect::<Vec<_>>(),
        vec![false, true]
    );
    assert!(!check.passed());
    assert_eq!(check.counts.held_by_base, Some(1));
}

/// schemas at the ref `stable`, locked at `commit`.
fn schemas_at(commit: &str) -> Dependency {
    on_github(
        "schemas",
        vec![declared(
            "flake.lock#/nodes/schemas",
            "schemas",
            Pin::Unknown("the ref stable spells no version".into()),
            Some(commit),
        )],
    )
}

#[test]
fn base_commit_moved_behind_the_same_ref_fails() {
    let elsewhere = "0d0c0b0a09080706050403020100ffeeddccbbaa";
    let check = against(vec![schemas_at(elsewhere)], vec![schemas_at(DIVERGED)]);
    assert!(refused(only(&check)));
    let stand = stands(&check)[0];
    assert_eq!(stand.state, PinState::Moved);
    let from = stand.from.as_ref().unwrap();
    assert_eq!(from.revision.as_deref(), Some(elsewhere));
    assert!(!check.passed());
}

#[test]
fn base_unknown_pin_stands_by_its_commit() {
    let check = against(vec![sluice_at(BEHIND)], vec![sluice_at(BEHIND)]);
    assert!(refused(only(&check)));
    assert_eq!(states(&check), vec![PinState::HeldByBase]);
    assert!(check.passed());

    let check = against(vec![sluice_at(BEHIND)], vec![sluice_at(DIVERGED)]);
    assert_eq!(states(&check), vec![PinState::Moved]);
    assert!(!check.passed());
}

/// flume at each location and version given.
fn flume_in(places: &[(&str, &str)]) -> Dependency {
    on_github(
        "flume",
        places
            .iter()
            .map(|(location, version)| declared(location, "flume", known(version), None))
            .collect(),
    )
}

#[test]
fn base_line_that_shifts_makes_no_pin_new() {
    let ci = ".github/workflows/ci.yml";
    let (nine, twelve) = (format!("{ci}:9"), format!("{ci}:12"));
    let check = against(
        vec![flume_in(&[(&nine, "0.32.0")])],
        vec![flume_in(&[(&twelve, "0.32.0")])],
    );
    assert_eq!(states(&check), vec![PinState::HeldByBase]);
    assert!(check.passed());
}

/// The one that stands is the one at its own location, whichever is read
/// first.
#[test]
fn base_second_declaration_is_new() {
    let then = [("flake.lock#/nodes/flume", "0.32.0")];
    let now = [
        ("devenv.lock#/nodes/flume", "0.32.0"),
        ("flake.lock#/nodes/flume", "0.32.0"),
    ];
    let check = against(vec![flume_in(&then)], vec![flume_in(&now)]);
    assert_eq!(states(&check), vec![PinState::New, PinState::HeldByBase]);
    assert!(!check.passed());
    assert_eq!(check.counts.held_by_base, Some(1));
}

#[test]
fn base_unread_on_both_sides_fails() {
    let check = judge_with_base(
        &reading(BINDING, vec![], vec![serde_unread()]),
        &base(vec![], vec![serde_unread()]),
        &ChannelAnswers::default(),
    );
    assert!(check.unread[0].fails);
    assert!(!check.passed());
    assert_eq!(
        check.base.unwrap().unread,
        vec![BaseUnread {
            location: serde_unread().location,
            reason: serde_unread().reason,
        }]
    );
}

/// The settings that name flume for timber's `channel`.
fn flume_on(channel: &str) -> String {
    format!(
        "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/flume\"]\nchannel = \"{channel}\"\n"
    )
}

fn timber(channel: &str) -> DependencyChannel {
    DependencyChannel::Timber {
        channel: channel.into(),
        component: None,
    }
}

/// The base and the checkout as they are read where the base's settings are
/// `then` and the checkout's are `now`, with `deps` and `unread` on both
/// sides.
fn resettled(then: &str, now: &str, deps: Vec<Dependency>, unread: Vec<Unread>) -> (Reading, Base) {
    let settings = Config::parse(then).unwrap();
    let mut reading = reading(now, deps.clone(), unread.clone());
    reading.config = reading.config.with_fallback(settings.clone());
    let base = Base {
        settings: BaseSettings::Read(Box::new(settings)),
        ..base(deps, unread)
    };
    (reading, base)
}

/// The check of flume at `version` on both sides, where the settings change
/// from `then` to `now`.
fn flume_resettled(version: &str, then: &str, now: &str) -> Check {
    let (reading, base) = resettled(then, now, vec![flume_at(version)], vec![]);
    judge_with_base(&reading, &base, &answers())
}

fn moved_channel(from: &str, to: Option<&str>) -> SettingsChange {
    SettingsChange {
        from: timber(from),
        to: to.map(timber),
    }
}

/// `check` gives flume's one pin as new for `change`, and names the change.
fn new_for(check: &Check, change: &SettingsChange) {
    assert_eq!(states(check), vec![PinState::New]);
    assert_eq!(stands(check)[0].settings.as_ref(), Some(change));
    assert_eq!(
        check.base.as_ref().unwrap().channels,
        vec![ChannelChange {
            identity: Identity::github("boomdrivedev", "flume"),
            change: change.clone(),
        }]
    );
}

#[test]
fn settings_channel_moved_makes_a_standing_pin_new() {
    let check = flume_resettled("0.32.0", &flume_on("beta"), &flume_on("stable"));
    assert!(refused(only(&check)));
    new_for(&check, &moved_channel("beta", Some("stable")));
    assert!(!check.passed());
    assert_eq!(check.counts.held_by_base, Some(0));
}

#[test]
fn settings_closer_entry_taken_out_moves_the_channel() {
    let then = format!("{}{BOOMDRIVEDEV}", flume_on("beta"));
    let check = flume_resettled("0.32.0", &then, BOOMDRIVEDEV);
    new_for(&check, &moved_channel("beta", Some("stable")));
    assert!(!check.passed());
}

#[test]
fn settings_channel_moved_to_one_that_holds_the_pin_passes_and_is_named() {
    let (reading, base) = resettled(
        &flume_on("stable"),
        &flume_on("alpha/x"),
        vec![flume_at("0.33.0")],
        vec![],
    );
    let answers = ChannelAnswers {
        channels: BTreeMap::from([(
            (Identity::github("boomdrivedev", "flume"), timber("alpha/x")),
            Ok(ChannelAnswered::Timber(ChannelHeld {
                head: Some("0.33.0".into()),
                versions: vec!["0.33.0".into()],
                ..ChannelHeld::default()
            })),
        )]),
    };
    let check = judge_with_base(&reading, &base, &answers);
    assert_eq!(only(&check), &Verdict::Held);
    new_for(&check, &moved_channel("stable", Some("alpha/x")));
    assert!(check.passed());
}

#[test]
fn settings_producer_taken_out_is_held_to_the_bases_channel() {
    let (reading, base) = resettled(&flume_on("stable"), "", vec![flume_at("0.32.0")], vec![]);
    assert_eq!(asks(&reading)[0].channel, stable());
    let check = judge_with_base(&reading, &base, &answers());
    assert!(refused(only(&check)));
    new_for(&check, &moved_channel("stable", None));
    assert!(!check.passed());
    assert_eq!(check.counts.no_channel, 0);
}

#[test]
fn settings_producer_taken_out_with_a_held_pin_passes() {
    let check = flume_resettled("0.31.2", &flume_on("stable"), "");
    assert_eq!(only(&check), &Verdict::Held);
    new_for(&check, &moved_channel("stable", None));
    assert!(check.passed());
}

#[test]
fn settings_unread_of_a_producer_taken_out_fails() {
    let archive = tarball("boomdrive-aarch64-darwin", BOOMDRIVE_ARCHIVE);
    let (reading, base) = resettled(BOOMDRIVEDEV, "", vec![], vec![archive]);
    let check = judge_with_base(&reading, &base, &answers());
    assert_eq!(check.unread[0].scope, bound("boomdrivedev/boomdrive-cloud"));
    assert!(!check.passed());
}

#[test]
fn settings_first_file_leaves_standing_pins() {
    let check = against(vec![flume_at("0.32.0")], vec![flume_at("0.32.0")]);
    assert_eq!(stands(&check)[0].settings, None);
    assert!(check.passed());

    // Nor does an entry for a producer that the base's settings name nowhere.
    let check = flume_resettled("0.32.0", "", &flume_on("stable"));
    assert_eq!(states(&check), vec![PinState::HeldByBase]);
    assert!(check.base.as_ref().unwrap().channels.is_empty());
    assert!(check.passed());
}

#[test]
fn settings_refused_in_the_base_make_every_pin_new() {
    let base = |version| Base {
        settings: BaseSettings::Refused("expected `=`".into()),
        ..base(vec![flume_at(version)], vec![])
    };
    let check = |version| {
        let reading = reading(BINDING, vec![flume_at(version)], vec![]);
        judge_with_base(&reading, &base(version), &answers())
    };
    let held = check("0.31.2");
    assert_eq!(states(&held), vec![PinState::New]);
    assert!(held.passed());
    assert_eq!(
        held.base.unwrap().settings_unread.as_deref(),
        Some("expected `=`")
    );
    assert!(!check("0.32.0").passed());
}

#[test]
fn settings_description_taken_out_is_named() {
    let binds = |names: &str| format!("[binding]\ndependency_descriptions = [{names}]\n");
    let out = |then: &str, now: &str| {
        let (reading, base) = resettled(then, now, vec![], vec![]);
        let check = judge_with_base(&reading, &base, &answers());
        assert!(check.passed());
        check.base.unwrap().descriptions
    };
    let (both, cargo) = (binds("\"nix-flake\", \"cargo\""), binds("\"cargo\""));
    assert_eq!(out(&both, &cargo), vec!["nix-flake".to_string()]);
    assert!(out(&cargo, &both).is_empty());
    // A base that names none binds each that recognises a file.
    assert_eq!(out("", &cargo), vec!["nix-flake".to_string()]);
    assert!(out(&cargo, "").is_empty());
}

/// The answers where flume's `channel` gave `answered`.
fn flume_answers(
    channel: DependencyChannel,
    answered: Result<ChannelAnswered, String>,
) -> ChannelAnswers {
    let flume = Identity::github("boomdrivedev", "flume");
    ChannelAnswers {
        channels: BTreeMap::from([((flume, channel), answered)]),
    }
}

/// A channel that the producer declares and nothing has moved is no
/// misspelt one: the pin is red, in words that say so.
#[test]
fn not_yet_a_pin_of_a_channel_with_no_release_is_refused() {
    let site = DependencyChannel::Timber {
        channel: "stable".into(),
        component: Some("site".into()),
    };
    let of_site = format!("{}component = \"site\"\n", flume_on("stable"));
    for (binding, channel, named) in [
        (flume_on("stable"), stable(), "stable"),
        (of_site, site, "stable of site"),
    ] {
        let reading = reading(&binding, vec![flume_at("0.32.0")], vec![]);
        let empty = Ok(ChannelAnswered::Timber(ChannelHeld::default()));
        let check = judge(&reading, &flume_answers(channel, empty));
        assert_eq!(
            only(&check),
            &Verdict::Refused(format!(
                "not yet: boomdrivedev/flume has released nothing on {named}; the pin 0.32.0 cannot have come from it"
            ))
        );
        assert!(!check.passed());
    }
}

const PIN_FIRST: &str = "move or take out the pin first, then its entry in .config/headwater.toml";

/// A producer taken out whose channel cannot be asked stays red, and the
/// words say what to do; a pin of a producer that stays says no such thing.
#[test]
fn leaving_an_unreached_producer_fails_and_says_what_to_do() {
    let down = || flume_answers(stable(), Err("connection refused".into()));
    let pins = || vec![flume_at("0.31.2")];
    let (reading, base) = resettled(&flume_on("stable"), "", pins(), vec![]);
    let check = judge_with_base(&reading, &base, &down());
    assert_eq!(
        only(&check),
        &Verdict::Unreached(format!("connection refused; {PIN_FIRST}"))
    );
    assert!(!check.passed());

    let (reading, base) = resettled(&flume_on("beta"), &flume_on("stable"), pins(), vec![]);
    let check = judge_with_base(&reading, &base, &down());
    assert_eq!(
        only(&check),
        &Verdict::Unreached("connection refused".into())
    );
}
