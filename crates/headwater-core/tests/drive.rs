//! The releases of a drive's repositories, from reports derived from fixed
//! readings and fixed lookup answers: which repositories each release is
//! offered to, and whose pin its facts are stated against. Each case says,
//! in its doc comment, the scenario of the release-captures spec it holds
//! the core to.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::breaking_changes::hold_back;
use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::drive::{held_back, releases, DriveRelease, RepositoryReport};
use headwater_core::held::{Acknowledgement, Word};
use headwater_core::report::{AdvisoryAnswered, Answered};
use headwater_core::seams::{
    Advisories, Advisory, BreakingVersion, Listed, Listing, NotesAnswer, UnreadVersion,
};
use headwater_core::{derive, Identity, Options, Reading, RepositoryState, RunAccount, TagScheme};
use proptest::prelude::*;
use serde_json::json;

const TOKIO: &str = "pkg:cargo/tokio";

/// One repository of the drive for a case: what it pins, what it ignores,
/// what OSV names at each version, a pin or a release, and the words given of its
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
            let osv = |version: &str| AdvisoryAnswered {
                lookup: "osv".into(),
                version: version.into(),
                answer: Advisories::Read(
                    repo.advised
                        .iter()
                        .filter(|(at, _)| *at == version)
                        .flat_map(|(_, named)| named.clone())
                        .collect(),
                ),
            };
            let advisories = BTreeMap::from([(id.clone(), vec![osv(repo.pin)])]);
            let run = RunAccount {
                release_advisories: BTreeMap::from([(
                    id.clone(),
                    versions.iter().map(|v| osv(v)).collect(),
                )]),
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

/// GHSA-rr8g-9fpq-6wmg names 1.43.0, `acme/infra`'s pin, and 1.43.1 too:
/// the capture of 1.43.1 names no advisory, and that of 1.43.2 names it.
#[test]
fn takes_drive_a_release_names_no_advisory_it_leaves_open() {
    let mut advised = Repo::new("acme/infra", "1.43.0");
    advised.advised = vec![("1.43.0", vec![ghsa_rr8g()]), ("1.43.1", vec![ghsa_rr8g()])];
    let read = reports(
        TOKIO,
        &["1.43.0", "1.43.1", "1.43.2"],
        vec![Repo::new("acme/web-app", "1.40.0"), advised],
    );
    let given = releases(&read);
    assert_eq!(release(&given, "1.43.1").facts["advisories"], "none");
    assert_eq!(
        release(&given, "1.43.2").facts["advisories"],
        json!(["GHSA-rr8g-9fpq-6wmg"])
    );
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

const APP: &str = "pkg:github/acme/app";
const DAY_AGO: &str = "2026-12-14T08:00:00Z";
const NOW: &str = "2026-12-15T08:00:00Z";

/// One repository that pins app on timber's `stable`, whose head is
/// 0.98.0, where timber could not read of it.
struct HeldRepo<'a> {
    name: &'a str,
    pin: &'a str,
    config: &'a str,
    /// What the advisory lookup answered of the pin.
    advised: Advisories,
    /// What it answered of 0.98.0.
    released: Advisories,
    /// When a run of the drive first could not read 0.98.0.
    first_unread_at: &'a str,
    breaking: &'a [&'a str],
}

impl<'a> HeldRepo<'a> {
    fn new(name: &'a str, pin: &'a str, first_unread_at: &'a str) -> HeldRepo<'a> {
        HeldRepo {
            name,
            pin,
            config: "",
            advised: Advisories::Read(vec![]),
            released: Advisories::Read(vec![]),
            first_unread_at,
            breaking: &[],
        }
    }

    /// Its report, at [`NOW`].
    fn report(self) -> RepositoryReport {
        let id = Identity::parse(APP).unwrap();
        let reading = reading(
            vec![Dependency {
                identity: id.clone(),
                declarations: vec![declared(
                    "nix-flake",
                    "flake.lock#/nodes/app",
                    self.pin,
                    None,
                )],
            }],
            self.config,
        );
        let mut answers = answered("timber", &["0.98.0"]);
        let Listing::Listed(releases) = &mut answers[0].listing else {
            panic!("not listed")
        };
        releases[0].breaking_unread = vec![UnreadVersion {
            version: "0.98.0".into(),
            reason: "no checkout has named it".into(),
        }];
        releases[0].breaking = self
            .breaking
            .iter()
            .map(|version| BreakingVersion {
                version: version.to_string(),
                notes: Some(notes_breaking("Drop --all")),
            })
            .collect();
        let mut answers = BTreeMap::from([(id.clone(), answers)]);
        let mut withheld = hold_back(&reading, &mut answers);
        withheld.get_mut(&id).unwrap().first_unread_at = self.first_unread_at.into();
        let advised = AdvisoryAnswered {
            lookup: "advisories".into(),
            version: self.pin.into(),
            answer: self.advised,
        };
        let run = RunAccount {
            held_back: withheld,
            release_advisories: BTreeMap::from([(
                id.clone(),
                vec![AdvisoryAnswered {
                    lookup: "advisories".into(),
                    version: "0.98.0".into(),
                    answer: self.released,
                }],
            )]),
            ..RunAccount::default()
        };
        assert_eq!(options().asked_at, NOW);
        let advised = BTreeMap::from([(id, vec![advised])]);
        RepositoryReport {
            repository: self.name.into(),
            report: derive(&reading, &answers, &advised, &run, &options()),
        }
    }
}

/// How many releases held back are due for `repo` alone, first unread now.
fn due_at_once(advised: Advisories) -> usize {
    let repo = HeldRepo {
        advised,
        ..HeldRepo::new("acme/web-app", "0.97.2", NOW)
    };
    held_back(&[repo.report()]).len()
}

#[test]
fn held_back_drive_an_advisory_is_at_once() {
    let named = HeldRepo {
        advised: Advisories::Read(vec![ghsa_rr8g()]),
        ..HeldRepo::new("acme/web-app", "0.97.2", NOW)
    };
    let read = [
        HeldRepo::new("acme/infra", "0.97.0", NOW).report(),
        named.report(),
    ];
    let given = held_back(&read);
    assert_eq!(given.len(), 1);
    let facts = &given[0].release.facts;
    assert_eq!(facts["advisories"], json!(["GHSA-rr8g-9fpq-6wmg"]));
    assert_eq!(facts["level"], "undecided");
    assert!(releases(&read).is_empty());
}

/// Advisories that could not be read are no advisory, and are said to be
/// unread once the day has passed.
#[test]
fn held_back_drive_unread_advisories_wait() {
    let unread = || Advisories::Unreached("HTTP 502".into());
    assert_eq!(due_at_once(unread()), 0);
    let read = [HeldRepo {
        advised: unread(),
        ..HeldRepo::new("acme/web-app", "0.97.2", DAY_AGO)
    }
    .report()];
    assert_eq!(held_back(&read)[0].release.facts["advisories"], "unread");
}

/// An advisory that names the pin and 0.98.0 too is not fixed by it, so the
/// release waits its day as any other.
#[test]
fn held_back_drive_an_advisory_it_leaves_open_waits() {
    let open = |first_unread_at| {
        let named = || Advisories::Read(vec![ghsa_rr8g()]);
        HeldRepo {
            advised: named(),
            released: named(),
            ..HeldRepo::new("acme/web-app", "0.97.2", first_unread_at)
        }
        .report()
    };
    assert!(held_back(&[open(NOW)]).is_empty());
    let read = [open(DAY_AGO)];
    assert_eq!(held_back(&read)[0].release.facts["advisories"], "none");
}

#[test]
fn held_back_drive_a_withdrawn_advisory_waits() {
    let withdrawn = Advisory {
        withdrawn: Some("2026-12-10T00:00:00Z".into()),
        ..ghsa_rr8g()
    };
    assert_eq!(due_at_once(Advisories::Read(vec![withdrawn])), 0);
    assert_eq!(due_at_once(Advisories::Read(vec![ghsa_rr8g()])), 1);
}

#[test]
fn held_back_drive_a_second_short_of_a_day_is_none() {
    let read = [HeldRepo::new("acme/web-app", "0.97.2", "2026-12-14T08:00:01Z").report()];
    assert_eq!(held_back(&read), vec![]);
}

/// The earliest of the repositories' times counts, whichever is read first.
#[test]
fn held_back_drive_a_day_is_given() {
    let mut read = vec![
        HeldRepo::new("acme/web-app", "0.97.2", NOW).report(),
        HeldRepo::new("acme/infra", "0.97.2", DAY_AGO).report(),
    ];
    for _ in 0..2 {
        let given = held_back(&read);
        assert_eq!(given.len(), 1);
        assert_eq!(given[0].first_unread_at, DAY_AGO);
        assert_eq!(given[0].lookup, "timber");
        let unread: Vec<&str> = given[0].unread.iter().map(|u| u.version.as_str()).collect();
        assert_eq!(unread, ["0.98.0"]);
        read.reverse();
    }
}

#[test]
fn held_back_drive_states_the_oldest_pin() {
    let read = [
        HeldRepo::new("acme/infra", "0.97.4", DAY_AGO).report(),
        HeldRepo::new("acme/web-app", "0.97.2", DAY_AGO).report(),
    ];
    let given = held_back(&read);
    assert_eq!(given.len(), 1);
    assert_eq!(pin_of(&given[0].release), "0.97.2");
    assert_eq!(
        given[0].release.offered_to,
        names(&["acme/infra", "acme/web-app"])
    );
}

#[test]
fn held_back_drive_stays_undecided_beside_a_known_break() {
    let read = [HeldRepo {
        breaking: &["0.97.5"],
        ..HeldRepo::new("acme/web-app", "0.97.2", DAY_AGO)
    }
    .report()];
    let given = held_back(&read);
    assert_eq!(given[0].release.facts["level"], "undecided");
    assert_eq!(given[0].release.breaking_changes[0].version, "0.97.5");
}

/// A repository that ignores the package takes no part: its older time and
/// pin count for nothing, and where it is the only one, nothing is given.
#[test]
fn held_back_drive_none_where_no_repository_takes_it() {
    let ignoring = || {
        HeldRepo {
            config: "[updates]\nignore = [\"pkg:github/acme/app\"]\n",
            ..HeldRepo::new("acme/web-app", "0.97.0", DAY_AGO)
        }
        .report()
    };
    assert_eq!(held_back(&[ignoring()]), vec![]);
    let taking = |first| HeldRepo::new("acme/infra", "0.97.2", first).report();
    assert_eq!(held_back(&[ignoring(), taking(NOW)]), vec![]);
    let read = [ignoring(), taking(DAY_AGO)];
    let given = held_back(&read);
    assert_eq!(given[0].release.offered_to, names(&["acme/infra"]));
    assert_eq!(pin_of(&given[0].release), "0.97.2");
}
