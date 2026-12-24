//! The releases of a drive's repositories, from reports derived from fixed
//! readings and fixed lookup answers: which repositories each release is
//! offered to, and whose pin its facts are stated against. Each case says,
//! in its doc comment, the scenario of the release-captures spec it holds
//! the core to.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::drive::{releases, DriveRelease, RepositoryReport};
use headwater_core::held::{Acknowledgement, Word};
use headwater_core::report::{AdvisoryAnswered, Answered};
use headwater_core::seams::{Advisories, Advisory, BreakingVersion, Listed, Listing, NotesAnswer};
use headwater_core::{derive, Identity, Options, Reading, RepositoryState, RunAccount, TagScheme};
use proptest::prelude::*;
use serde_json::json;

const TOKIO: &str = "pkg:cargo/tokio";

/// One repository of the drive for a case: what it pins, what it ignores,
/// what OSV names at each of its pins, and the words given of its
/// releases.
struct Repo<'a> {
    name: &'a str,
    pin: &'a str,
    config: String,
    advised: Vec<(&'a str, Vec<Advisory>)>,
    acknowledged: Vec<(&'a str, Word)>,
}

impl<'a> Repo<'a> {
    fn new(name: &'a str, pin: &'a str) -> Repo<'a> {
        Repo {
            name,
            pin,
            config: String::new(),
            advised: vec![],
            acknowledged: vec![],
        }
    }

    fn ignoring(self, identity: &str) -> Repo<'a> {
        Repo {
            config: format!("[updates]\nignore = [\"{identity}\"]\n"),
            ..self
        }
    }
}

fn declared(description: &str, location: &str, pin: &str, label: Option<&str>) -> Declaration {
    Declaration {
        description: description.into(),
        location: location.into(),
        says: String::new(),
        pin: Pin::Known(pin.into()),
        label: label.map(str::to_string),
        tag_scheme: Some(TagScheme::default()),
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    }
}

fn reading(dependencies: Vec<Dependency>, config: &str) -> Reading {
    Reading {
        state: RepositoryState {
            path: PathBuf::from("/work/fixture"),
            commit: Some("4f2e9c1".into()),
            changes: false,
        },
        deps: Deps {
            dependencies,
            unread: vec![],
        },
        config: Config::parse(config).unwrap(),
        descriptions: vec!["cargo".into()],
    }
}

fn listed(version: &str) -> Listed {
    Listed {
        tag: format!("v{version}"),
        version: version.into(),
        date: Some("2026-12-01T10:00:00Z".into()),
        link: format!("https://example.invalid/v{version}"),
        prerelease: Some(false),
        withdrawn: false,
        notes: Some(("fixture-notes".into(), NotesAnswer::Text("a fix\n".into()))),
        upstream_facts: BTreeMap::new(),
        breaking: vec![],
        breaking_unread: vec![],
    }
}

fn answered(lookup: &str, versions: &[&str]) -> Vec<Answered> {
    vec![Answered {
        lookup: lookup.into(),
        notes_lookup: Some("fixture-notes".into()),
        listing: Listing::Listed(versions.iter().map(|v| listed(v)).collect()),
        asked_at: "2026-12-15T08:00:00Z".into(),
        held: None,
    }]
}

fn options() -> Options {
    Options {
        notes_bytes: None,
        asked_at: "2026-12-15T08:00:00Z".into(),
        headwater: "9c1786a960ddfa50f30e8739c1130313336b0c18".into(),
        disregard_acknowledgements: false,
    }
}

/// GHSA-rr8g-9fpq-6wmg as OSV gives it.
fn ghsa_rr8g() -> Advisory {
    Advisory {
        id: "GHSA-rr8g-9fpq-6wmg".into(),
        aliases: vec![],
        summary: Some("tokio broadcast channel calls clone in parallel".into()),
        severity: vec![],
        database_severity: Some("LOW".into()),
        withdrawn: None,
        link: "https://osv.dev/vulnerability/GHSA-rr8g-9fpq-6wmg".into(),
    }
}

/// The report of each repository of `repos`, each declaring `identity` at
/// its pin in `Cargo.lock`, and the lookup listing `versions`.
fn reports(identity: &str, versions: &[&str], repos: Vec<Repo<'_>>) -> Vec<RepositoryReport> {
    let id = Identity::parse(identity).unwrap();
    repos
        .into_iter()
        .map(|repo| {
            let dependency = Dependency {
                identity: id.clone(),
                declarations: vec![declared(
                    "cargo",
                    &format!("Cargo.lock#/package/{}", id.name()),
                    repo.pin,
                    None,
                )],
            };
            let answers = BTreeMap::from([(id.clone(), answered("cargo-index", versions))]);
            let advisories = BTreeMap::from([(
                id.clone(),
                std::iter::once(repo.pin)
                    .map(|pin| AdvisoryAnswered {
                        lookup: "osv".into(),
                        version: pin.into(),
                        answer: Advisories::Read(
                            repo.advised
                                .iter()
                                .filter(|(at, _)| *at == pin)
                                .flat_map(|(_, named)| named.clone())
                                .collect(),
                        ),
                    })
                    .collect(),
            )]);
            let run = RunAccount {
                acknowledgements: repo
                    .acknowledged
                    .iter()
                    .map(|(version, word)| Acknowledgement {
                        repository: repo.name.into(),
                        identity: identity.into(),
                        version: (*version).into(),
                        word: *word,
                        by: "Ada <ada@example.com>".into(),
                        at: "2026-12-10T09:05:00Z".into(),
                    })
                    .collect(),
                ..RunAccount::default()
            };
            RepositoryReport {
                repository: repo.name.into(),
                report: derive(
                    &reading(vec![dependency], &repo.config),
                    &answers,
                    &advisories,
                    &run,
                    &options(),
                ),
            }
        })
        .collect()
}

/// The drive release of `version`, which must be given once.
fn release<'a>(given: &'a [DriveRelease<'a>], version: &str) -> &'a DriveRelease<'a> {
    let found: Vec<&DriveRelease> = given.iter().filter(|r| r.version == version).collect();
    assert_eq!(found.len(), 1, "{version} given {} times", found.len());
    found[0]
}

fn names(repositories: &[&str]) -> Vec<String> {
    repositories.iter().map(|r| r.to_string()).collect()
}

fn pin_of(release: &DriveRelease<'_>) -> String {
    release.stated.dependency.pin.version.clone().unwrap()
}

/// Two repositories take one release: `acme/web-app` and `acme/infra`
/// each pin tokio at 1.43.0, and 1.43.1 is newer.
#[test]
fn takes_drive_two_repositories_take_one_release() {
    let read = reports(
        TOKIO,
        &["1.43.0", "1.43.1"],
        vec![
            Repo::new("acme/web-app", "1.43.0"),
            Repo::new("acme/infra", "1.43.0"),
        ],
    );
    let given = releases(&read);
    assert_eq!(given.len(), 1);
    let release = release(&given, "1.43.1");
    assert_eq!(release.identity.to_string(), TOKIO);
    assert_eq!(release.offered_to, names(&["acme/web-app", "acme/infra"]));
    assert_eq!(release.stated_for, release.offered_to);
    assert_eq!(
        release
            .uses
            .iter()
            .map(|u| (u.repository, u.offered))
            .collect::<Vec<_>>(),
        vec![("acme/web-app", true), ("acme/infra", true)]
    );
}

/// A repository that ignores the package: `acme/web-app`'s
/// `[updates] ignore` names tokio.
#[test]
fn takes_drive_a_repository_that_ignores_is_not_offered() {
    let read = reports(
        TOKIO,
        &["1.43.0", "1.43.1"],
        vec![
            Repo::new("acme/web-app", "1.43.0").ignoring(TOKIO),
            Repo::new("acme/infra", "1.43.0"),
        ],
    );
    let given = releases(&read);
    let release = release(&given, "1.43.1");
    assert_eq!(release.offered_to, names(&["acme/infra"]));
    assert_eq!(
        release
            .uses
            .iter()
            .map(|u| (u.repository, u.offered))
            .collect::<Vec<_>>(),
        vec![("acme/web-app", false), ("acme/infra", true)]
    );
}

/// A repository at the release: `acme/web-app` pins tokio at 1.43.0,
/// `acme/infra` at 1.43.1, and 1.43.1 is the newest.
#[test]
fn takes_drive_a_repository_at_the_release_is_not_offered() {
    let read = reports(
        TOKIO,
        &["1.43.0", "1.43.1"],
        vec![
            Repo::new("acme/web-app", "1.43.0"),
            Repo::new("acme/infra", "1.43.1"),
        ],
    );
    let given = releases(&read);
    assert_eq!(given.len(), 1);
    let release = release(&given, "1.43.1");
    assert_eq!(release.offered_to, names(&["acme/web-app"]));
    assert_eq!(release.uses.len(), 1);
}

/// No repository takes the release: the one repository read ignores
/// tokio. The release is still given, offered to none, its facts stated
/// for every repository that uses it.
#[test]
fn takes_drive_no_repository_takes_the_release() {
    let read = reports(
        TOKIO,
        &["1.43.0", "1.43.1"],
        vec![Repo::new("acme/web-app", "1.43.0").ignoring(TOKIO)],
    );
    let given = releases(&read);
    let release = release(&given, "1.43.1");
    assert!(release.offered_to.is_empty());
    assert_eq!(release.stated_for, names(&["acme/web-app"]));
    assert_eq!(pin_of(release), "1.43.0");
}

/// A release dismissed in one repository: `acme/web-app` and `acme/infra`
/// each pin lodash at 4.17.20, npm lists 4.17.21, and `acme/web-app`
/// dismissed it.
#[test]
fn takes_drive_a_release_dismissed_in_one_repository() {
    let mut dismissing = Repo::new("acme/web-app", "4.17.20");
    dismissing.acknowledged = vec![("4.17.21", Word::Dismissed)];
    let read = reports(
        "pkg:npm/lodash",
        &["4.17.20", "4.17.21"],
        vec![dismissing, Repo::new("acme/infra", "4.17.20")],
    );
    let given = releases(&read);
    let release = release(&given, "4.17.21");
    assert_eq!(release.offered_to, names(&["acme/infra"]));
    assert_eq!(release.uses.len(), 1);
}

/// Two pins of one release: `acme/web-app` pins tokio at 1.40.0 and
/// `acme/infra` at 1.43.0, both take it, and 1.43.1 is newer: the capture
/// states the pin 1.40.0 and the level `minor`.
#[test]
fn takes_drive_the_oldest_pin_states_the_facts() {
    let read = reports(
        TOKIO,
        &["1.40.0", "1.43.0", "1.43.1"],
        vec![
            Repo::new("acme/infra", "1.43.0"),
            Repo::new("acme/web-app", "1.40.0"),
        ],
    );
    let given = releases(&read);
    let release = release(&given, "1.43.1");
    assert_eq!(release.stated.repository, "acme/web-app");
    assert_eq!(pin_of(release), "1.40.0");
    assert_eq!(release.facts["pin"], json!("1.40.0"));
    assert_eq!(release.facts["level"], json!("minor"));
    assert_eq!(release.offered_to, names(&["acme/infra", "acme/web-app"]));
}

/// The report of `repository`, pinning `identity` at `pin`, with `lookup`
/// listing `versions`.
fn report_by(
    repository: &str,
    identity: &str,
    pin: &str,
    config: &str,
    lookup: &str,
    versions: &[&str],
) -> RepositoryReport {
    let id = Identity::parse(identity).unwrap();
    let dependency = Dependency {
        identity: id.clone(),
        declarations: vec![declared("cargo", "Cargo.lock#/package/a", pin, None)],
    };
    RepositoryReport {
        repository: repository.into(),
        report: derive(
            &reading(vec![dependency], config),
            &BTreeMap::from([(id, answered(lookup, versions))]),
            &BTreeMap::new(),
            &RunAccount::default(),
            &options(),
        ),
    }
}

/// `acme/infra` pins sluice at 0.97.0 on no channel, and `acme/web-app` at
/// 0.97.2 on timber's `stable`: 0.97.5 names both lookups, against the
/// oldest pin. A repository that ignores sluice adds none, since the facts
/// are not stated for it.
#[test]
fn timber_at_once_lookup_is_the_union_of_the_stated_uses() {
    let sluice = "pkg:github/boomdrivedev/sluice";
    let ignoring = format!("[updates]\nignore = [\"{sluice}\"]\n");
    let by = |repository, pin, config, lookup| {
        report_by(repository, sluice, pin, config, lookup, &["0.97.5"])
    };
    let read = [
        by("acme/infra", "0.97.0", "", "github-releases"),
        by("acme/web-app", "0.97.2", "", "timber"),
        by("acme/site", "0.97.1", "", "timber"),
        by("acme/old", "0.90.0", ignoring.as_str(), "mise"),
    ];
    let given = releases(&read);
    let release = release(&given, "0.97.5");
    assert_eq!(release.facts["pin"], json!("0.97.0"));
    assert_eq!(
        release.facts["lookup"],
        json!(["github-releases", "timber"])
    );
}

/// An advisory naming the newer pin alone: GHSA-rr8g-9fpq-6wmg names
/// 1.43.0, `acme/infra`'s pin, and not 1.40.0, `acme/web-app`'s; the
/// capture states it.
#[test]
fn takes_drive_an_advisory_naming_the_newer_pin_alone() {
    let mut advised = Repo::new("acme/infra", "1.43.0");
    advised.advised = vec![("1.43.0", vec![ghsa_rr8g()])];
    let read = reports(
        TOKIO,
        &["1.40.0", "1.43.0", "1.43.1"],
        vec![Repo::new("acme/web-app", "1.40.0"), advised],
    );
    let given = releases(&read);
    let release = release(&given, "1.43.1");
    assert_eq!(pin_of(release), "1.40.0");
    assert_eq!(
        release.stated.release.facts["advisories"],
        json!("none"),
        "the oldest pin's own word"
    );
    assert_eq!(release.facts["advisories"], json!(["GHSA-rr8g-9fpq-6wmg"]));
}

/// An older pin in a repository that ignores the package: `acme/web-app`
/// pins tokio at 1.40.0 and ignores it, `acme/infra` pins it at 1.43.0 and
/// takes it; the capture states 1.43.0, the level `patch`, offered to
/// `acme/infra`.
#[test]
fn takes_drive_an_ignoring_repositorys_older_pin_states_nothing() {
    let read = reports(
        TOKIO,
        &["1.40.0", "1.43.0", "1.43.1"],
        vec![
            Repo::new("acme/web-app", "1.40.0").ignoring(TOKIO),
            Repo::new("acme/infra", "1.43.0"),
        ],
    );
    let given = releases(&read);
    let release = release(&given, "1.43.1");
    assert_eq!(pin_of(release), "1.43.0");
    assert_eq!(release.facts["level"], json!("patch"));
    assert_eq!(release.offered_to, names(&["acme/infra"]));
    assert_eq!(release.stated_for, names(&["acme/infra"]));
    assert_eq!(release.uses.len(), 2);
}

/// A label from a repository at the release: `acme/tools`'s watch list
/// labels `pkg:github/jdx/mise` `mise` at 2026.11.9, `acme/web-app`
/// declares it unlabelled at 2026.10.10, and 2026.11.9 is the newest.
#[test]
fn takes_drive_a_label_from_a_repository_at_the_release() {
    let mise = Identity::github("jdx", "mise");
    let read: Vec<RepositoryReport> = [
        (
            "acme/tools",
            declared(
                "watch-list",
                "headwater.watch.toml#/mise",
                "2026.11.9",
                Some("mise"),
            ),
        ),
        (
            "acme/web-app",
            declared("mise", "mise.toml#/tools/mise", "2026.10.10", None),
        ),
    ]
    .into_iter()
    .map(|(name, declaration)| {
        let answers = BTreeMap::from([(
            mise.clone(),
            answered("github-releases", &["2026.10.10", "2026.11.9"]),
        )]);
        RepositoryReport {
            repository: name.into(),
            report: derive(
                &reading(
                    vec![Dependency {
                        identity: mise.clone(),
                        declarations: vec![declaration],
                    }],
                    "",
                ),
                &answers,
                &BTreeMap::new(),
                &RunAccount::default(),
                &options(),
            ),
        }
    })
    .collect();
    let given = releases(&read);
    let release = release(&given, "2026.11.9");
    assert_eq!(release.label.as_deref(), Some("mise"));
    assert_eq!(release.offered_to, names(&["acme/web-app"]));
    assert_eq!(
        release.stated.dependency.declarations[0].description,
        "mise"
    );
}

proptest! {
    /// For repositories each pinning tokio at a generated patch of 1.0 and
    /// ignoring it or not, with every patch up to 1.0.6 listed: each
    /// release is given where any repository pins an older version, its
    /// `offered_to` names exactly each that does not ignore it and pins an
    /// older version, in order, and its stated pin is the oldest of their
    /// pins, else of every pin older than the release.
    #[test]
    fn takes_drive_property_offered_to_and_the_oldest_pin(
        drive in prop::collection::vec((0u32..6, any::<bool>()), 1..6)
    ) {
        let names: Vec<String> = (0..drive.len()).map(|i| format!("acme/r{i}")).collect();
        let pins: Vec<String> = drive.iter().map(|(patch, _)| format!("1.0.{patch}")).collect();
        let listing: Vec<String> = (0..=6).map(|patch| format!("1.0.{patch}")).collect();
        let listing: Vec<&str> = listing.iter().map(String::as_str).collect();
        let repos = drive
            .iter()
            .enumerate()
            .map(|(i, (_, ignores))| {
                let repo = Repo::new(&names[i], &pins[i]);
                if *ignores { repo.ignoring(TOKIO) } else { repo }
            })
            .collect();
        let read = reports(TOKIO, &listing, repos);
        let given = releases(&read);
        for release_patch in 0..=6u32 {
            let version = format!("1.0.{release_patch}");
            let users: Vec<(usize, u32, bool)> = drive
                .iter()
                .enumerate()
                .filter(|(_, (patch, _))| *patch < release_patch)
                .map(|(i, (patch, ignores))| (i, *patch, *ignores))
                .collect();
            if users.is_empty() {
                prop_assert!(given.iter().all(|r| r.version != version), "{version} given");
                continue;
            }
            let release = release(&given, &version);
            let offered: Vec<&(usize, u32, bool)> =
                users.iter().filter(|(_, _, ignores)| !ignores).collect();
            prop_assert_eq!(
                &release.offered_to,
                &offered.iter().map(|(i, _, _)| names[*i].clone()).collect::<Vec<_>>()
            );
            let stated: Vec<u32> = if offered.is_empty() {
                users.iter().map(|(_, patch, _)| *patch).collect()
            } else {
                offered.iter().map(|(_, patch, _)| *patch).collect()
            };
            let oldest = stated.iter().min().unwrap();
            prop_assert_eq!(pin_of(release), format!("1.0.{oldest}"));
        }
    }
}

/// The report of `repository`, pinning sluice at `pin` on timber's
/// `stable`, whose head is `head`, where timber says that each of
/// `breaking` holds a breaking change, with its notes.
fn on_stable(
    repository: &str,
    pin: &str,
    config: &str,
    head: &str,
    breaking: &[(&str, NotesAnswer)],
) -> RepositoryReport {
    let id = Identity::github("boomdrivedev", "sluice");
    let dependency = Dependency {
        identity: id.clone(),
        declarations: vec![declared("cargo", "Cargo.lock#/package/a", pin, None)],
    };
    let mut answers = answered("timber", &[head]);
    let Listing::Listed(releases) = &mut answers[0].listing else {
        panic!("not listed")
    };
    releases[0].breaking = breaking
        .iter()
        .map(|(version, notes)| BreakingVersion {
            version: version.to_string(),
            notes: Some(notes.clone()),
        })
        .collect();
    RepositoryReport {
        repository: repository.into(),
        report: derive(
            &reading(vec![dependency], config),
            &BTreeMap::from([(id, answers)]),
            &BTreeMap::new(),
            &RunAccount::default(),
            &options(),
        ),
    }
}

fn notes_breaking(line: &str) -> NotesAnswer {
    NotesAnswer::Text(format!("### Breaking changes\n- {line}\n"))
}

/// `acme/infra` pins sluice at 0.97.0, the oldest pin, on no channel, where
/// nothing says that 0.98.0 holds a breaking change; `acme/web-app` is on
/// `stable`, where timber says so.
#[test]
fn breaking_drive_is_major_where_the_oldest_pin_is_on_no_channel() {
    let sluice = "pkg:github/boomdrivedev/sluice";
    let read = [
        report_by(
            "acme/infra",
            sluice,
            "0.97.0",
            "",
            "github-releases",
            &["0.98.0"],
        ),
        on_stable(
            "acme/web-app",
            "0.97.2",
            "",
            "0.98.0",
            &[("0.98.0", notes_breaking("Drop --all"))],
        ),
    ];
    let given = releases(&read);
    let release = release(&given, "0.98.0");
    assert_eq!(release.facts["pin"], json!("0.97.0"));
    assert_eq!(release.stated.release.facts["level"], json!("minor"));
    assert_eq!(release.facts["level"], json!("major"));
}

/// Each version once, oldest first, with its lines from the use that has
/// them, whichever was read first.
#[test]
fn breaking_drive_joins_each_version_once_oldest_first() {
    let unread = NotesAnswer::Unread("lost".into());
    let (old, new) = (notes_breaking("Drop --all"), notes_breaking("Drop --none"));
    let read = [
        on_stable("acme/a", "0.97.5", "", "0.98.0", &[("0.98.0", unread)]),
        on_stable(
            "acme/b",
            "0.97.2",
            "",
            "0.98.0",
            &[("0.98.0", new), ("0.97.5", old)],
        ),
    ];
    let given = releases(&read);
    let joined: Vec<(&str, &[String])> = release(&given, "0.98.0")
        .breaking_changes
        .iter()
        .map(|c| (c.version.as_str(), c.lines.as_slice()))
        .collect();
    assert_eq!(
        joined,
        [
            ("0.97.5", &["Drop --all".to_string()][..]),
            ("0.98.0", &["Drop --none".to_string()][..]),
        ]
    );
}

#[test]
fn breaking_drive_leaves_out_a_repository_that_ignores_it() {
    let ignoring = "[updates]\nignore = [\"pkg:github/boomdrivedev/sluice\"]\n";
    let at = |repository, pin, config| {
        let breaking = [("0.97.5", notes_breaking("Drop --all"))];
        on_stable(repository, pin, config, "0.97.6", &breaking)
    };
    let read = [
        at("acme/web-app", "0.97.2", ignoring),
        at("acme/infra", "0.97.5", ""),
    ];
    let given = releases(&read);
    let release = release(&given, "0.97.6");
    assert_eq!(release.facts["level"], json!("patch"));
    assert_eq!(release.breaking_changes, vec![]);
}
