//! `headwater check`'s judgement over readings built here and the answers
//! their dependency channels gave: each pin of each declaration of every
//! dependency that has a dependency channel is held, refused or
//! unreached, a dependency with none is counted and asked nothing, and a
//! declaration that could not be read fails the check where its
//! description can declare a dependency the binding names.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::check::{asks, judge, Asked, Check, UnreadCheck, Verdict};
use headwater_core::config::DependencyChannel;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin, Unread};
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

/// flume's `stable`, promoted to 0.31.0 and then 0.31.2, and schemas'
/// `stable` at its head, which descends from `BEHIND` and not from
/// `DIVERGED`.
fn answers() -> ChannelAnswers {
    let mut channels = BTreeMap::new();
    channels.insert(
        (Identity::github("boomdrivedev", "flume"), stable()),
        Ok(ChannelAnswered::Timber(ChannelHeld {
            head: Some("0.31.2".into()),
            versions: vec!["0.31.0".into(), "0.31.2".into()],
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
    let down = "timber's serving process at 127.0.0.1:7420 did not answer: connection refused; `timber status --page` in a checkout of boomdrivedev/flume starts it";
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

fn unread(description: &str, location: &str, reason: &str) -> Unread {
    Unread {
        description: description.into(),
        location: location.into(),
        reason: reason.into(),
    }
}

/// `Cargo.toml#/dependencies/serde`, unread since `Cargo.lock` does not
/// parse.
fn serde_unread() -> Unread {
    unread(
        "cargo",
        "Cargo.toml#/dependencies/serde",
        "the lock Cargo.lock does not parse: expected `=`, found newline",
    )
}

/// The root input `tools` of `flake.lock`, of type `git`.
fn tools_unread() -> Unread {
    unread(
        "nix-flake",
        "flake.lock#/nodes/tools",
        "the input tools is of type git, and only an input the lock records on GitHub has an identity (C.2)",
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

/// Whether each unread declaration of `check` fails it, by its location.
fn failing(check: &Check) -> Vec<(&str, bool)> {
    check
        .unread
        .iter()
        .map(|unread| (unread.location.as_str(), unread.fails))
        .collect()
}

#[test]
fn unread_scope_a_cargo_declaration_fails_where_the_binding_names_github() {
    let reading = reading(BOOMDRIVEDEV, vec![], vec![serde_unread()]);
    let check = judge(&reading, &ChannelAnswers::default());
    assert_eq!(
        check.unread,
        vec![UnreadCheck {
            description: "cargo".into(),
            location: "Cargo.toml#/dependencies/serde".into(),
            reason: "the lock Cargo.lock does not parse: expected `=`, found newline".into(),
            fails: true,
        }]
    );
    assert_eq!(check.counts.unread, 1);
    assert!(!check.passed());
}

#[test]
fn unread_scope_a_flake_input_of_another_type_fails() {
    let binding =
        "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n";
    let reading = reading(binding, vec![], vec![tools_unread()]);
    let check = judge(&reading, &ChannelAnswers::default());
    assert_eq!(failing(&check), vec![("flake.lock#/nodes/tools", true)]);
    assert!(check.unread[0].reason.contains("of type git"));
    assert_eq!(check.counts.unread, 1);
    assert!(!check.passed());
}

#[test]
fn unread_scope_every_pin_held_and_one_unread_fails() {
    let reading = reading(
        BOOMDRIVEDEV,
        vec![flume_held()],
        vec![unread(
            "npm",
            "package.json",
            "package.json does not parse: expected value at line 1 column 1",
        )],
    );
    let check = judge(&reading, &answers());
    assert_eq!(only(&check), &Verdict::Held);
    assert_eq!(failing(&check), vec![("package.json", true)]);
    assert_eq!(check.counts.held, 1);
    assert_eq!(check.counts.unread, 1);
    assert!(!check.passed());
}

#[test]
fn unread_scope_a_go_declaration_fails_nothing_where_the_binding_names_github() {
    let reading = reading(
        BOOMDRIVEDEV,
        vec![flume_held()],
        vec![unread(
            "go",
            "go.mod",
            "go.mod does not parse: line 3: a require names no version",
        )],
    );
    let check = judge(&reading, &answers());
    assert_eq!(only(&check), &Verdict::Held);
    assert_eq!(failing(&check), vec![("go.mod", false)]);
    assert_eq!(check.counts.unread, 0);
    assert!(check.passed());
}

#[test]
fn unread_scope_a_flake_input_fails_nothing_where_the_binding_names_crates_alone() {
    let binding = "[[timber]]\nidentities = [\"pkg:cargo/weir\"]\nchannel = \"stable\"\n";
    let reading = reading(binding, vec![], vec![tools_unread()]);
    let check = judge(&reading, &ChannelAnswers::default());
    assert_eq!(failing(&check), vec![("flake.lock#/nodes/tools", false)]);
    assert_eq!(check.counts.unread, 0);
    assert!(check.passed());
}

/// An unread declaration of each description, its location the
/// description's own name.
fn one_of_each() -> Vec<Unread> {
    DESCRIPTIONS
        .iter()
        .map(|(profile, _, _)| unread(profile, profile, "it does not parse"))
        .collect()
}

#[test]
fn unread_scope_a_github_prefix_reaches_each_description_of_github() {
    let binding = "[[git]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nbranch = \"stable\"\n";
    let reading = reading(binding, vec![], one_of_each());
    let check = judge(&reading, &ChannelAnswers::default());
    assert_eq!(
        failing(&check),
        vec![
            ("nix-flake", true),
            ("devenv", true),
            ("npm", true),
            ("python", true),
            ("cargo", true),
            ("go", false),
            ("mise", true),
            ("github-actions", true),
            ("container-images", false),
            ("watch-list", true),
        ]
    );
    assert_eq!(check.counts.unread, 8);
    assert!(!check.passed());
}

#[test]
fn unread_scope_a_prefix_shorter_than_a_type_fails_every_unread() {
    let binding = "[[timber]]\nprefixes = [\"pkg:\"]\nchannel = \"stable\"\n";
    let reading = reading(binding, vec![], one_of_each());
    let check = judge(&reading, &ChannelAnswers::default());
    assert!(
        check.unread.iter().all(|unread| unread.fails),
        "{:?}",
        check.unread
    );
    assert_eq!(check.counts.unread, DESCRIPTIONS.len());
    assert!(!check.passed());
}

/// An unread declaration of no description fails, even where the binding
/// names no dependency channel at all.
#[test]
fn unread_scope_an_unread_of_no_description_fails() {
    let reading = reading(
        "",
        vec![],
        vec![unread(
            "tiers declaration",
            ".config/headwater.toml",
            "it does not parse",
        )],
    );
    let check = judge(&reading, &ChannelAnswers::default());
    assert_eq!(failing(&check), vec![(".config/headwater.toml", true)]);
    assert_eq!(check.counts.unread, 1);
    assert!(!check.passed());
}
