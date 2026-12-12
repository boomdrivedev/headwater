//! `headwater check`'s judgement over readings built here and the answers
//! their dependency channels gave: each pin of each declaration of every
//! dependency that has a dependency channel is held, refused or
//! unreached, and a dependency with none is counted and asked nothing.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::check::{asks, judge, Asked, Check, Verdict};
use headwater_core::config::DependencyChannel;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin, Unread};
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

fn reading(dependencies: Vec<Dependency>, unread: Vec<Unread>) -> Reading {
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
        config: Config::parse(BINDING).unwrap(),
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

/// lodash, which no entry names, is asked of no channel and counted; an
/// unread declaration is named and fails nothing.
#[test]
fn dependency_channel_a_dependency_with_no_channel_is_counted_and_not_asked() {
    let unread = Unread {
        description: "npm".into(),
        location: "apps/package-lock.json".into(),
        reason: "it does not parse".into(),
    };
    let reading = reading(
        vec![Dependency {
            identity: Identity::parse("pkg:npm/lodash").unwrap(),
            declarations: vec![declared(
                "package-lock.json#/packages/node_modules/lodash",
                "lodash",
                known("4.17.21"),
                None,
            )],
        }],
        vec![unread.clone()],
    );
    assert!(asks(&reading).is_empty());
    let check = judge(&reading, &ChannelAnswers::default());
    assert!(check.pins.is_empty());
    assert_eq!(check.counts.no_channel, 1);
    assert_eq!(check.unread, vec![unread]);
    assert!(check.passed());
}

/// flume at 0.31.2 in `flake.lock` and at 0.31.0 in `mise.toml` is two
/// pins, each held by `stable` and each given with its location.
#[test]
fn dependency_channel_each_declaration_is_its_own_pin() {
    let reading = reading(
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
