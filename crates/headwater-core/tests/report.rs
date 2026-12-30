//! The derivation against fixed readings and fixed lookup answers. Each
//! case says, in its doc comment, what of a report it holds the core to.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use headwater_core::breaking_changes::{hold_back, BreakingChange};
use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use headwater_core::held::{tiers, Acknowledgement, Held, HeldAnswer, Word};
use headwater_core::host_steps::{HostSteps, NamedStep, UnreadNotes};
use headwater_core::release_files::MissingFile;
use headwater_core::report::{AdvisoriesStatus, AdvisoryAnswered, Answered, HeldReport, Status};
use headwater_core::seams::{
    Advisories, Advisory, BreakingVersion, Listed, Listing, NotesAnswer, Severity, UnreadVersion,
};
use headwater_core::{
    derive, Identity, Level, Options, Reading, Report, RepositoryState, RunAccount, TagScheme,
};
use proptest::prelude::*;

fn declared(location: &str, pin: Pin, label: &str, range: Option<&str>) -> Declaration {
    Declaration {
        description: "fixture".into(),
        location: location.into(),
        says: String::new(),
        pin,
        label: Some(label.into()),
        tag_scheme: Some(TagScheme::default()),
        range: range.map(str::to_string),
        claims: vec![format!("{location}.claim")],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    }
}

fn dependency(owner: &str, repo: &str, declarations: Vec<Declaration>) -> Dependency {
    Dependency {
        identity: Identity::github(owner, repo),
        declarations,
    }
}

/// A dependency of any Package URL type, as an npm or Cargo description
/// would read it.
fn dependency_of(purl: &str, declarations: Vec<Declaration>) -> Dependency {
    Dependency {
        identity: Identity::parse(purl).unwrap(),
        declarations,
    }
}

/// GHSA-35jh-r3h4-6jhm as OSV gives it, withdrawn where `withdrawn` says.
fn ghsa_35jh(withdrawn: Option<&str>) -> Advisory {
    Advisory {
        id: "GHSA-35jh-r3h4-6jhm".into(),
        aliases: vec!["CVE-2021-23337".into()],
        summary: Some("Command Injection in lodash".into()),
        severity: vec![Severity {
            kind: "CVSS_V3".into(),
            score: "CVSS:3.1/AV:N/AC:L/PR:H/UI:N/S:U/C:H/I:H/A:H".into(),
        }],
        database_severity: Some("HIGH".into()),
        withdrawn: withdrawn.map(str::to_string),
        link: "https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm".into(),
    }
}

/// OSV's answer for `version`.
fn osv(version: &str, answer: Advisories) -> AdvisoryAnswered {
    AdvisoryAnswered {
        lookup: "osv".into(),
        version: version.into(),
        answer,
    }
}

fn lodash_at_both_pins() -> Dependency {
    dependency_of(
        "pkg:npm/lodash",
        vec![
            declared(
                "package-lock.json#/packages/a",
                Pin::Known("4.17.20".into()),
                "lodash",
                None,
            ),
            declared(
                "package-lock.json#/packages/b",
                Pin::Known("4.17.21".into()),
                "lodash",
                None,
            ),
        ],
    )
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
            unread: vec![Unread {
                description: "nix-flake".into(),
                location: "flake.lock#/nodes/rex".into(),
                reason: "the input rex is of type tarball".into(),
                input: None,
            }],
        },
        config: Config::parse(config).unwrap(),
        descriptions: vec!["fixture".into()],
    }
}

fn release(version: &str, prerelease: bool, notes: NotesAnswer) -> Listed {
    Listed {
        tag: format!("v{version}"),
        version: version.into(),
        date: Some("2026-10-12T10:02:00Z".into()),
        link: format!("https://example.invalid/v{version}"),
        prerelease: Some(prerelease),
        withdrawn: false,
        notes: Some(("fixture-notes".into(), notes)),
        upstream_facts: BTreeMap::new(),
        breaking: vec![],
        breaking_unread: vec![],
    }
}

fn listed(releases: Vec<Listed>) -> Vec<Answered> {
    vec![Answered {
        lookup: "fixture".into(),
        notes_lookup: Some("fixture-notes".into()),
        asked_at: "2026-10-17T08:00:00Z".into(),
        held: None,
        listing: Listing::Listed(releases),
    }]
}

fn options(notes_bytes: Option<usize>) -> Options {
    Options {
        notes_bytes,
        asked_at: "2026-10-17T08:00:00Z".into(),
        headwater: "9c1786a960ddfa50f30e8739c1130313336b0c18".into(),
        disregard_acknowledgements: false,
    }
}

fn find<'a>(report: &'a Report, identity: &str) -> &'a headwater_core::report::DependencyReport {
    report
        .tiers
        .iter()
        .flat_map(|t| t.dependencies.iter())
        .chain(report.unplaced.iter())
        .find(|d| d.identity.to_string() == identity)
        .unwrap_or_else(|| panic!("{identity} is not in the report"))
}

fn text(notes: &str) -> NotesAnswer {
    NotesAnswer::Text(notes.into())
}

/// Levels from the versions alone, and a newer prerelease held back where
/// neither the pin nor the tier asks for it.
#[test]
fn s16_levels_and_prereleases() {
    let r = reading(
        vec![dependency(
            "acme",
            "ui",
            vec![declared("a", Pin::Known("1.4.2".into()), "ui", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "ui"),
        listed(vec![
            release("1.4.1", false, text("old")),
            release("1.4.2", false, text("the pin's own")),
            release("2.0.0-rc.1", true, text("rc")),
            release("1.5.0", false, text("BREAKING: everything changed")),
            release("1.4.3", false, text("fix")),
        ]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let ui = find(&report, "pkg:github/acme/ui");
    let newer: Vec<(&str, Level)> = ui
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .map(|r| (r.version.as_str(), r.level))
        .collect();
    assert_eq!(
        newer,
        vec![("1.5.0", Level::Minor), ("1.4.3", Level::Patch)]
    );
    assert_eq!(ui.prereleases_left_out, 1);
    assert_eq!(ui.status, Status::Read);

    // The tier that asks for prereleases holds it, at level prerelease.
    let r = reading(
        r.deps.dependencies.clone(),
        "[tiers.favorites]\nidentities = [\"pkg:github/acme/ui\"]\nprereleases = true\n",
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let ui = find(&report, "pkg:github/acme/ui");
    let first = &ui.newer.as_ref().unwrap()[0];
    assert_eq!(
        (first.version.as_str(), first.level),
        ("2.0.0-rc.1", Level::Prerelease)
    );
    assert_eq!(ui.tier.as_deref(), Some("favorites"));
}

/// An unknown pin is never "nothing newer"; an identity no lookup knows is
/// said so; an unread declaration is in every report.
#[test]
fn three_unknown_pins_and_fifty_eight_unknown_identities() {
    let r = reading(
        vec![
            dependency(
                "nixos",
                "nixpkgs",
                vec![declared(
                    "n",
                    Pin::Unknown("a branch".into()),
                    "nixpkgs",
                    None,
                )],
            ),
            dependency(
                "acme",
                "lost",
                vec![declared("l", Pin::Known("1.0.0".into()), "lost", None)],
            ),
        ],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("nixos", "nixpkgs"),
        listed(vec![release("25.5.0", false, NotesAnswer::WroteNothing)]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let nixpkgs = find(&report, "pkg:github/nixos/nixpkgs");
    assert_eq!(nixpkgs.newer, None);
    assert_eq!(nixpkgs.newest.as_ref().unwrap().version, "25.5.0");
    assert!(nixpkgs.pin.unknown.as_deref().unwrap().contains("a branch"));
    let lost = find(&report, "pkg:github/acme/lost");
    assert_eq!(lost.status, Status::KnownToNoLookup);
    assert_eq!(lost.newer, None);
    assert_eq!(report.unread_declarations.len(), 1);
}

/// An unreached lookup makes the dependency unread with the reason, and
/// other dependencies are reported as usual.
#[test]
fn s3_an_unreached_lookup_is_unread_with_its_reason() {
    let r = reading(
        vec![
            dependency(
                "acme",
                "down",
                vec![declared("d", Pin::Known("1.0.0".into()), "down", None)],
            ),
            dependency(
                "acme",
                "up",
                vec![declared("u", Pin::Known("1.0.0".into()), "up", None)],
            ),
        ],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "down"),
        vec![Answered {
            lookup: "fixture".into(),
            notes_lookup: None,
            asked_at: "2026-10-17T08:00:00Z".into(),
            held: None,
            listing: Listing::Unreached("HTTP 502".into()),
        }],
    );
    answers.insert(
        Identity::github("acme", "up"),
        listed(vec![release(
            "1.0.1",
            false,
            NotesAnswer::Unread("timed out".into()),
        )]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let down = find(&report, "pkg:github/acme/down");
    assert!(matches!(&down.status, Status::Unread { reason } if reason.contains("HTTP 502")));
    assert_eq!(down.newer, None);
    let up = find(&report, "pkg:github/acme/up");
    let notes = &up.newer.as_ref().unwrap()[0].notes[0];
    assert_eq!(
        (notes.state, notes.reason.as_deref()),
        ("unread", Some("timed out"))
    );
}

/// A dependency one lookup leaves unreached and another lists is unread
/// with the unreached lookup's reason alone, and gives the newer releases
/// the listing lookup gave.
#[test]
fn sixteen_a_lookup_unreached_beside_one_that_lists() {
    let r = reading(
        vec![dependency(
            "cli",
            "cli",
            vec![declared("m", Pin::Known("2.62.0".into()), "gh", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("cli", "cli"),
        vec![
            Answered {
                lookup: "mise".into(),
                notes_lookup: None,
                asked_at: "2026-10-17T08:00:00Z".into(),
                held: None,
                listing: Listing::Unreached("mise.toml is not trusted".into()),
            },
            Answered {
                lookup: "github-releases".into(),
                notes_lookup: Some("fixture-notes".into()),
                asked_at: "2026-10-17T08:00:00Z".into(),
                held: None,
                listing: Listing::Listed(vec![
                    release("2.62.0", false, text("the pin's own")),
                    release("2.63.0", false, text("fix")),
                ]),
            },
        ],
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let cli = find(&report, "pkg:github/cli/cli");
    assert_eq!(
        cli.status,
        Status::Unread {
            reason: "mise: mise.toml is not trusted".into()
        }
    );
    let newer: Vec<&str> = cli
        .newer
        .as_ref()
        .expect("the listing lookup's newer releases")
        .iter()
        .map(|r| r.version.as_str())
        .collect();
    assert_eq!(newer, vec!["2.63.0"]);
}

/// A release whose order against the pin cannot be decided is beside the
/// newer ones, never among them and never left out.
#[test]
fn seven_undecided_releases_are_given_apart() {
    let r = reading(
        vec![dependency(
            "acme",
            "cal",
            vec![declared("c", Pin::Known("1.0.0".into()), "cal", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "cal"),
        listed(vec![release("2026.10", false, text("calendar"))]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let cal = find(&report, "pkg:github/acme/cal");
    assert_eq!(cal.newer.as_ref().unwrap().len(), 0);
    assert_eq!(cal.undecided[0].version, "2026.10");
    assert_eq!(cal.undecided[0].level, Level::Undecided);
}

/// The oldest declared pin decides, and each release is marked inside or
/// outside each declaration's range.
#[test]
fn s13_ranges_mark_releases_and_the_oldest_pin_decides() {
    let r = reading(
        vec![dependency(
            "acme",
            "client",
            vec![
                declared(
                    "pyproject",
                    Pin::Known("3.2.0".into()),
                    "client",
                    Some("^3.0"),
                ),
                declared("tools", Pin::Known("3.1.0".into()), "client", None),
            ],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "client"),
        listed(vec![
            release("3.2.0", false, text("minor")),
            release("4.0.0", false, text("major")),
        ]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let client = find(&report, "pkg:github/acme/client");
    assert_eq!(client.pin.version.as_deref(), Some("3.1.0"));
    let marks: Vec<(&str, bool)> = client
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .map(|r| (r.version.as_str(), r.ranges[0].inside))
        .collect();
    assert_eq!(marks, vec![("4.0.0", false), ("3.2.0", true)]);
}

/// Notes whole and unchanged, or the leading portion asked for cut at a
/// line's end, with the whole's size.
#[test]
fn s7_notes_whole_or_a_portion() {
    let long: String = (0..4096)
        .map(|n| format!("line {n} of the notes\n"))
        .collect();
    let r = reading(
        vec![dependency(
            "acme",
            "big",
            vec![declared("b", Pin::Known("1.0.0".into()), "big", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "big"),
        listed(vec![release("1.1.0", false, text(&long))]),
    );
    let whole = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let notes = &find(&whole, "pkg:github/acme/big").newer.as_ref().unwrap()[0].notes[0];
    assert_eq!(notes.text.as_deref(), Some(long.as_str()));
    assert_eq!(notes.whole, Some(true));
    assert!(long.len() > 40 * 1024);

    let part = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(Some(1000)),
    );
    let notes = &find(&part, "pkg:github/acme/big").newer.as_ref().unwrap()[0].notes[0];
    let given = notes.text.as_deref().unwrap();
    assert!(given.len() <= 1000 && given.ends_with('\n') && long.starts_with(given));
    assert_eq!((notes.whole, notes.bytes), (Some(false), Some(long.len())));
}

/// A release's identity is its Package URL with its version, and its facts
/// are read from the reading and the lookup alone.
#[test]
fn seventy_one_facts_and_ten_identity() {
    let r = reading(
        vec![dependency(
            "Acme",
            "UI",
            vec![declared("a", Pin::Known("1.0.0".into()), "ui", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "ui"),
        listed(vec![release("1.0.1", false, text("x"))]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let release = &find(&report, "pkg:github/acme/ui").newer.as_ref().unwrap()[0];
    assert_eq!(release.release, "pkg:github/acme/ui@1.0.1");
    let facts = serde_json::Value::Object(release.facts.clone());
    assert_eq!(
        facts,
        serde_json::json!({
            "identity": "pkg:github/acme/ui", "label": ["ui"], "tier": "default",
            "pin": "1.0.0", "version": "1.0.1", "level": "patch", "date": "2026-10-12",
            "advisories": "known to no lookup", "lookup": ["fixture"]
        })
    );
}

/// Two tiers naming one identity alike leave it unread naming both, and
/// every other dependency is reported as usual.
#[test]
fn s14_two_tiers_alike() {
    let r = reading(
        vec![
            dependency("acme", "twin", vec![declared("t", Pin::Known("1.0.0".into()), "twin", None)]),
            dependency("acme", "solo", vec![declared("s", Pin::Known("1.0.0".into()), "solo", None)]),
        ],
        "[tiers.a]\nidentities = [\"pkg:github/acme/twin\"]\n[tiers.b]\nidentities = [\"pkg:github/acme/twin\"]\n",
    );
    let report = derive(
        &r,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let twin = find(&report, "pkg:github/acme/twin");
    assert!(matches!(&twin.status, Status::Unread { reason } if reason.contains("a and b")));
    assert_eq!(report.unplaced.len(), 1);
    assert_eq!(
        find(&report, "pkg:github/acme/solo").tier.as_deref(),
        Some("default")
    );
}

/// The same reading, answers and options give the same report.
#[test]
fn thirty_two_the_derivation_is_deterministic() {
    let r = reading(
        vec![dependency(
            "acme",
            "ui",
            vec![declared("a", Pin::Known("1.0.0".into()), "ui", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "ui"),
        listed(vec![
            release("1.0.2", false, text("b")),
            release("1.0.1", false, text("a")),
        ]),
    );
    let one = serde_json::to_string(&derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    ))
    .unwrap();
    let two = serde_json::to_string(&derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    ))
    .unwrap();
    assert_eq!(one, two);
}

/// A dependency of any identity, its declarations by one description.
fn of(identity: &str, description: &str, declarations: Vec<Declaration>) -> Dependency {
    Dependency {
        identity: Identity::parse(identity).unwrap(),
        declarations: declarations
            .into_iter()
            .map(|d| Declaration {
                description: description.into(),
                ..d
            })
            .collect(),
    }
}

/// A release as a lookup that gives no prerelease mark lists it.
fn unmarked(version: &str) -> Listed {
    Listed {
        prerelease: None,
        ..release(version, false, NotesAnswer::WroteNothing)
    }
}

fn newer(report: &Report, identity: &str) -> Vec<(String, Level)> {
    find(report, identity)
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .map(|r| (r.version.clone(), r.level))
        .collect()
}

/// A PyPI dependency's releases are newer by PEP 440's order, a post
/// release after its final, and an older one is not held.
#[test]
fn six_a_pypi_dependency_is_newer_by_pep_440() {
    let r = reading(
        vec![of(
            "pkg:pypi/fastapi",
            "python",
            vec![declared("p", Pin::Known("0.115.0".into()), "fastapi", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:pypi/fastapi").unwrap(),
        listed(vec![
            unmarked("0.115.0.post1"),
            unmarked("0.115.4"),
            unmarked("0.114.2"),
        ]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    assert_eq!(
        newer(&report, "pkg:pypi/fastapi"),
        vec![
            ("0.115.4".to_string(), Level::Patch),
            ("0.115.0.post1".to_string(), Level::Patch)
        ]
    );
    assert!(find(&report, "pkg:pypi/fastapi").undecided.is_empty());
}

/// A calendar tag scheme's release is newer field by field, at level
/// undecided; with no calendar scheme, the same versions are undecided
/// against the pin.
#[test]
fn seventy_a_calendar_tag_scheme_levels_undecided() {
    let calendar = TagScheme {
        prefix: "v".into(),
        calendar: true,
    };
    let r = reading(
        vec![of(
            "pkg:github/jdx/mise",
            "watch-list",
            vec![Declaration {
                tag_scheme: Some(calendar),
                ..declared("m", Pin::Known("2026.10.10".into()), "mise", None)
            }],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("jdx", "mise"),
        listed(vec![unmarked("2026.11.9"), unmarked("2026.9.30")]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    assert_eq!(
        newer(&report, "pkg:github/jdx/mise"),
        vec![("2026.11.9".to_string(), Level::Undecided)]
    );

    let r = reading(
        vec![dependency(
            "acme",
            "cal",
            vec![declared("c", Pin::Known("2026.9".into()), "cal", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "cal"),
        listed(vec![unmarked("2026.10")]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let cal = find(&report, "pkg:github/acme/cal");
    assert!(cal.newer.as_ref().unwrap().is_empty());
    assert_eq!(cal.undecided[0].version, "2026.10");
    assert_eq!(cal.undecided[0].level, Level::Undecided);
}

/// A PEP 440 range marks each release by its specifiers, and the marks
/// leave none out.
#[test]
fn fifty_six_a_pep_440_range_marks() {
    let r = reading(
        vec![of(
            "pkg:pypi/fastapi",
            "python",
            vec![declared(
                "pyproject.toml#/project/dependencies/fastapi",
                Pin::Known("0.115.0".into()),
                "fastapi",
                Some(">=0.110,<0.116"),
            )],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:pypi/fastapi").unwrap(),
        listed(vec![unmarked("0.115.4"), unmarked("0.116.0")]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let marks: Vec<(&str, bool)> = find(&report, "pkg:pypi/fastapi")
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .map(|r| (r.version.as_str(), r.ranges[0].inside))
        .collect();
    assert_eq!(marks, vec![("0.116.0", false), ("0.115.4", true)]);
}

/// Where no lookup marks a prerelease, the version's own rules do:
/// PEP 440's `rc` and `dev` and Semantic Versioning's pre-release
/// identifiers, each left out where neither the pin nor the tier asks for
/// it, and held at level prerelease where the tier does.
#[test]
fn eight_an_unmarked_prerelease_by_its_rules() {
    let dependencies = vec![
        of(
            "pkg:pypi/fastapi",
            "python",
            vec![declared("p", Pin::Known("0.115.0".into()), "fastapi", None)],
        ),
        of(
            "pkg:npm/react",
            "npm",
            vec![declared("n", Pin::Known("18.3.1".into()), "react", None)],
        ),
    ];
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:pypi/fastapi").unwrap(),
        listed(vec![
            unmarked("0.116.0rc1"),
            unmarked("0.117.0.dev2"),
            unmarked("0.115.4"),
        ]),
    );
    answers.insert(
        Identity::parse("pkg:npm/react").unwrap(),
        listed(vec![unmarked("19.0.0-rc.1"), unmarked("18.3.2")]),
    );
    let report = derive(
        &reading(dependencies.clone(), ""),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    assert_eq!(
        newer(&report, "pkg:pypi/fastapi"),
        vec![("0.115.4".to_string(), Level::Patch)]
    );
    assert_eq!(find(&report, "pkg:pypi/fastapi").prereleases_left_out, 2);
    assert_eq!(
        newer(&report, "pkg:npm/react"),
        vec![("18.3.2".to_string(), Level::Patch)]
    );
    assert_eq!(find(&report, "pkg:npm/react").prereleases_left_out, 1);

    let asking = "[tiers.all]\nprefixes = [\"pkg:\"]\nprereleases = true\n";
    let report = derive(
        &reading(dependencies, asking),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let fastapi = newer(&report, "pkg:pypi/fastapi");
    assert!(fastapi.contains(&("0.116.0rc1".to_string(), Level::Prerelease)));
    assert!(fastapi.contains(&("0.117.0.dev2".to_string(), Level::Prerelease)));
    assert!(
        newer(&report, "pkg:npm/react").contains(&("19.0.0-rc.1".to_string(), Level::Prerelease))
    );
}

/// An advisory naming one of a dependency's two pins makes it affected,
/// given once with the pin it names, its lookup and what OSV gave of it;
/// and the report's binding names the advisory lookup asked.
#[test]
fn eighteen_affected_by_an_advisory_naming_one_of_two_pins() {
    let r = reading(vec![lodash_at_both_pins()], "");
    let mut advisories = BTreeMap::new();
    advisories.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![
            osv("4.17.20", Advisories::Read(vec![ghsa_35jh(None)])),
            osv("4.17.21", Advisories::Read(vec![])),
        ],
    );
    let report = derive(
        &r,
        &BTreeMap::new(),
        &advisories,
        &RunAccount::default(),
        &options(None),
    );
    let lodash = find(&report, "pkg:npm/lodash");
    assert_eq!(
        lodash.advisories.status,
        AdvisoriesStatus::Read { affected: true }
    );
    assert_eq!(lodash.advisories.named.len(), 1);
    let named = &lodash.advisories.named[0];
    assert_eq!(named.advisory, "GHSA-35jh-r3h4-6jhm");
    assert_eq!(named.pins, vec!["4.17.20"]);
    assert_eq!(named.lookup, "osv");
    assert_eq!(named.aliases, vec!["CVE-2021-23337"]);
    assert_eq!(
        named.summary.as_deref(),
        Some("Command Injection in lodash")
    );
    assert_eq!(named.database_severity.as_deref(), Some("HIGH"));
    assert_eq!(named.severity[0].kind, "CVSS_V3");
    assert_eq!(
        named.link,
        "https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm"
    );
    let asked = &lodash.advisories.lookups[0];
    assert_eq!(
        (asked.lookup.as_str(), asked.answer, asked.versions.clone()),
        (
            "osv",
            "read",
            vec!["4.17.20".to_string(), "4.17.21".to_string()]
        )
    );
    assert_eq!(report.binding.advisory_lookups, vec!["osv"]);

    let json = serde_json::to_value(&lodash.advisories).unwrap();
    assert_eq!(json["status"], "read");
    assert_eq!(json["affected"], true);
    assert_eq!(json["named"][0]["withdrawn"], serde_json::Value::Null);
}

/// A dependency whose pins no advisory names is read and not affected; and
/// a report of a flake's `pkg:github` dependency alone, which no advisory
/// lookup answered for, names no advisory lookup.
#[test]
fn eighteen_affected_by_none_where_no_advisory_names_a_pin() {
    let r = reading(
        vec![dependency_of(
            "pkg:cargo/time",
            vec![declared(
                "Cargo.lock#/package/time",
                Pin::Known("0.3.36".into()),
                "time",
                None,
            )],
        )],
        "",
    );
    let mut advisories = BTreeMap::new();
    advisories.insert(
        Identity::parse("pkg:cargo/time").unwrap(),
        vec![osv("0.3.36", Advisories::Read(vec![]))],
    );
    let report = derive(
        &r,
        &BTreeMap::new(),
        &advisories,
        &RunAccount::default(),
        &options(None),
    );
    let time = find(&report, "pkg:cargo/time");
    assert_eq!(
        time.advisories.status,
        AdvisoriesStatus::Read { affected: false }
    );
    assert!(time.advisories.named.is_empty());

    let r = reading(
        vec![dependency(
            "boomdrivedev",
            "sluice",
            vec![declared(
                "flake.lock#/nodes/sluice",
                Pin::Known("0.97.2".into()),
                "sluice",
                None,
            )],
        )],
        "",
    );
    let report = derive(
        &r,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    assert!(report.binding.advisory_lookups.is_empty());
    assert_eq!(
        find(&report, "pkg:github/boomdrivedev/sluice")
            .advisories
            .status,
        AdvisoriesStatus::KnownToNoLookup
    );
}

/// A withdrawn advisory no longer names a version as unsafe: the one
/// advisory naming a pin, withdrawn, is given as OSV gave it, with its
/// withdrawn time, and the dependency is not affected.
#[test]
fn eighteen_withdrawn_advisory_affects_nothing() {
    let r = reading(
        vec![dependency_of(
            "pkg:npm/lodash",
            vec![declared(
                "package-lock.json#/packages/a",
                Pin::Known("4.17.20".into()),
                "lodash",
                None,
            )],
        )],
        "",
    );
    let mut advisories = BTreeMap::new();
    advisories.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![osv(
            "4.17.20",
            Advisories::Read(vec![ghsa_35jh(Some("2026-09-01T00:00:00Z"))]),
        )],
    );
    let report = derive(
        &r,
        &BTreeMap::new(),
        &advisories,
        &RunAccount::default(),
        &options(None),
    );
    let lodash = find(&report, "pkg:npm/lodash");
    assert_eq!(
        lodash.advisories.status,
        AdvisoriesStatus::Read { affected: false }
    );
    assert_eq!(
        lodash.advisories.named[0].withdrawn.as_deref(),
        Some("2026-09-01T00:00:00Z")
    );
}

/// OSV unreached leaves lodash's advisories unread naming `osv: HTTP 503`,
/// neither affected nor not; the dependency is unread naming it, and keeps
/// the newer release its release lookup listed.
#[test]
fn eighteen_never_none_when_osv_is_unreached() {
    let r = reading(
        vec![dependency_of(
            "pkg:npm/lodash",
            vec![declared(
                "package-lock.json#/packages/a",
                Pin::Known("4.17.20".into()),
                "lodash",
                None,
            )],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        listed(vec![release("4.17.21", false, text("fixes"))]),
    );
    let mut advisories = BTreeMap::new();
    advisories.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![osv("4.17.20", Advisories::Unreached("HTTP 503".into()))],
    );
    let report = derive(
        &r,
        &answers,
        &advisories,
        &RunAccount::default(),
        &options(None),
    );
    let lodash = find(&report, "pkg:npm/lodash");
    assert_eq!(
        lodash.advisories.status,
        AdvisoriesStatus::Unread {
            reason: "osv: HTTP 503".into()
        }
    );
    let json = serde_json::to_value(&lodash.advisories).unwrap();
    assert!(json.get("affected").is_none(), "{json}");
    assert_eq!(
        lodash.status,
        Status::Unread {
            reason: "osv: HTTP 503".into()
        }
    );
    assert_eq!(lodash.newer.as_ref().unwrap()[0].version, "4.17.21");
}

/// An identity no advisory lookup answered for, as every flake input is, is
/// known to no lookup, neither affected nor not.
#[test]
fn eighteen_never_none_for_an_identity_no_advisory_lookup_knows() {
    let r = reading(
        vec![dependency(
            "boomdrivedev",
            "sluice",
            vec![declared(
                "flake.lock#/nodes/sluice",
                Pin::Known("0.97.2".into()),
                "sluice",
                None,
            )],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("boomdrivedev", "sluice"),
        listed(vec![release("0.97.5", false, text("a fix"))]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let sluice = find(&report, "pkg:github/boomdrivedev/sluice");
    assert_eq!(sluice.advisories.status, AdvisoriesStatus::KnownToNoLookup);
    let json = serde_json::to_value(&sluice.advisories).unwrap();
    assert_eq!(json["status"], "known_to_no_lookup");
    assert!(json.get("affected").is_none(), "{json}");
    assert_eq!(sluice.status, Status::Read);
}

/// A dependency whose one declaration gives no known pin is of unknown pin,
/// neither affected nor not.
#[test]
fn eighteen_never_none_for_an_unknown_pin() {
    let r = reading(
        vec![dependency_of(
            "pkg:npm/left-pad",
            vec![declared(
                "package.json#/dependencies/left-pad",
                Pin::Unknown("a git branch".into()),
                "left-pad",
                None,
            )],
        )],
        "",
    );
    let report = derive(
        &r,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let left_pad = find(&report, "pkg:npm/left-pad");
    assert_eq!(left_pad.advisories.status, AdvisoriesStatus::PinUnknown);
    let json = serde_json::to_value(&left_pad.advisories).unwrap();
    assert_eq!(json["status"], "pin_unknown");
    assert!(json.get("affected").is_none(), "{json}");
}

/// Notes that name a CVE make nothing affected, and are given as upstream
/// wrote them, whatever OSV answered.
#[test]
fn nineteen_advisories_stand_apart_from_notes() {
    let r = reading(
        vec![dependency_of(
            "pkg:npm/lodash",
            vec![declared(
                "package-lock.json#/packages/a",
                Pin::Known("4.17.20".into()),
                "lodash",
                None,
            )],
        )],
        "",
    );
    let notes = "## 4.17.21\n\nFixes CVE-2021-23337\n";
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        listed(vec![release("4.17.21", false, text(notes))]),
    );
    let mut advisories = BTreeMap::new();
    advisories.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![osv("4.17.20", Advisories::Read(vec![]))],
    );
    let report = derive(
        &r,
        &answers,
        &advisories,
        &RunAccount::default(),
        &options(None),
    );
    let lodash = find(&report, "pkg:npm/lodash");
    assert_eq!(
        lodash.advisories.status,
        AdvisoriesStatus::Read { affected: false }
    );
    assert!(lodash.advisories.named.is_empty());
    let release = &lodash.newer.as_ref().unwrap()[0];
    assert_eq!(release.notes[0].text.as_deref(), Some(notes));
    assert_eq!(release.notes[0].whole, Some(true));
}

/// Each release's facts name the advisories, not withdrawn, that name its
/// dependency's pins and not the release; else `none` where they were read and none names them;
/// never a list of no values, which weir refuses as a fact.
#[test]
fn seventy_one_facts_name_the_advisories() {
    let time = dependency_of(
        "pkg:cargo/time",
        vec![declared(
            "Cargo.lock#/package/time",
            Pin::Known("0.3.36".into()),
            "time",
            None,
        )],
    );
    let r = reading(vec![lodash_at_both_pins(), time], "");
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        listed(vec![release("4.17.22", false, text("x"))]),
    );
    answers.insert(
        Identity::parse("pkg:cargo/time").unwrap(),
        listed(vec![release("0.3.37", false, text("y"))]),
    );
    let mut withdrawn = ghsa_35jh(Some("2026-09-01T00:00:00Z"));
    withdrawn.id = "GHSA-0000-0000-0000".into();
    let mut advisories = BTreeMap::new();
    advisories.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![
            osv(
                "4.17.20",
                Advisories::Read(vec![ghsa_35jh(None), withdrawn]),
            ),
            osv("4.17.21", Advisories::Read(vec![])),
        ],
    );
    advisories.insert(
        Identity::parse("pkg:cargo/time").unwrap(),
        vec![osv("0.3.36", Advisories::Read(vec![]))],
    );
    let report = derive(
        &r,
        &answers,
        &advisories,
        &RunAccount {
            release_advisories: BTreeMap::from([(
                Identity::parse("pkg:npm/lodash").unwrap(),
                vec![osv("4.17.22", Advisories::Read(vec![]))],
            )]),
            ..RunAccount::default()
        },
        &options(None),
    );
    let fact = |identity: &str| {
        find(&report, identity).newer.as_ref().unwrap()[0].facts["advisories"].clone()
    };
    assert_eq!(
        fact("pkg:npm/lodash"),
        serde_json::json!(["GHSA-35jh-r3h4-6jhm"])
    );
    assert_eq!(fact("pkg:cargo/time"), serde_json::json!("none"));
}

/// The `advisories` fact of lodash 4.17.22, where OSV answered `pins` of
/// its pins 4.17.20 and 4.17.21, and `released` of its releases.
fn fact_of_4_17_22(pins: [Vec<Advisory>; 2], released: Vec<AdvisoryAnswered>) -> serde_json::Value {
    let identity = Identity::parse("pkg:npm/lodash").unwrap();
    let [older, newer] = pins.map(Advisories::Read);
    let report = derive(
        &reading(vec![lodash_at_both_pins()], ""),
        &BTreeMap::from([(
            identity.clone(),
            listed(vec![release("4.17.22", false, text("x"))]),
        )]),
        &BTreeMap::from([(
            identity.clone(),
            vec![osv("4.17.20", older), osv("4.17.21", newer)],
        )]),
        &RunAccount {
            release_advisories: BTreeMap::from([(identity, released)]),
            ..RunAccount::default()
        },
        &options(None),
    );
    find(&report, "pkg:npm/lodash").newer.as_ref().unwrap()[0].facts["advisories"].clone()
}

/// An advisory that names the release too, by its own identity or as
/// another database's by an alias, is not fixed by it; one that was
/// withdrawn names it no longer; and one whose lookup did not answer of the
/// release leaves the fact unread, where any names a pin.
#[test]
fn seventy_one_a_release_an_advisory_still_names_does_not_fix_it() {
    let named = || [vec![ghsa_35jh(None)], vec![]];
    let still = |advisory| vec![osv("4.17.22", Advisories::Read(vec![advisory]))];
    let fixed = serde_json::json!(["GHSA-35jh-r3h4-6jhm"]);

    assert_eq!(fact_of_4_17_22(named(), still(ghsa_35jh(None))), "none");
    let mut alias = ghsa_35jh(None);
    alias.id = "OTHER-2021-1".into();
    assert_eq!(fact_of_4_17_22(named(), still(alias)), "none");
    let mut unrelated = ghsa_35jh(None);
    unrelated.id = "GHSA-0000-0000-0000".into();
    unrelated.aliases = vec![];
    assert_eq!(fact_of_4_17_22(named(), still(unrelated)), fixed);
    let withdrawn = ghsa_35jh(Some("2026-09-01T00:00:00Z"));
    assert_eq!(fact_of_4_17_22(named(), still(withdrawn)), fixed);

    let unreached = Advisories::Unreached("HTTP 503".into());
    assert_eq!(
        fact_of_4_17_22(named(), vec![osv("4.17.22", unreached)]),
        "unread"
    );
    assert_eq!(fact_of_4_17_22(named(), vec![]), "unread");
    assert_eq!(fact_of_4_17_22([vec![], vec![]], vec![]), "none");
}

/// The advisory names the newer pin alone, 4.17.21: the release 4.17.21,
/// newer than the older pin, is no update of it and fixes nothing.
#[test]
fn seventy_one_a_release_fixes_only_a_pin_it_would_replace() {
    let identity = Identity::parse("pkg:npm/lodash").unwrap();
    let versions = ["4.17.21", "4.17.22"];
    let report = derive(
        &reading(vec![lodash_at_both_pins()], ""),
        &BTreeMap::from([(
            identity.clone(),
            listed(versions.map(|v| release(v, false, text("x"))).to_vec()),
        )]),
        &BTreeMap::from([(
            identity.clone(),
            vec![
                osv("4.17.20", Advisories::Read(vec![])),
                osv("4.17.21", Advisories::Read(vec![ghsa_35jh(None)])),
            ],
        )]),
        &RunAccount {
            release_advisories: BTreeMap::from([(
                identity,
                versions.map(|v| osv(v, Advisories::Read(vec![]))).to_vec(),
            )]),
            ..RunAccount::default()
        },
        &options(None),
    );
    let facts: BTreeMap<&str, &serde_json::Value> = find(&report, "pkg:npm/lodash")
        .newer
        .iter()
        .flatten()
        .map(|r| (r.version.as_str(), &r.facts["advisories"]))
        .collect();
    assert_eq!(*facts["4.17.21"], "none");
    assert_eq!(
        *facts["4.17.22"],
        serde_json::json!(["GHSA-35jh-r3h4-6jhm"])
    );
}

/// The step that sluice's notes name under `Moving a host`, as the
/// family prints it.
const MOVE_QUEUE: &str = "Move queue.toml to sluice.toml on each host. ([1a2b3c4](https://github.com/boomdrivedev/sluice/commit/1a2b3c4))";

/// Notes as the family prints them, naming `step` under `Moving a host`
/// between two other sections.
fn notes_naming(step: &str) -> NotesAnswer {
    text(&format!(
        "### Features\n\n- Land a bolt on green. ([0f0f0f0](https://github.com/boomdrivedev/sluice/commit/0f0f0f0))\n\n### Moving a host\n\n- {step}\n\n### Tools\n\n- sluice\n"
    ))
}

/// Notes as the family prints them where a host takes no step by hand.
fn naming_no_step() -> NotesAnswer {
    text("### Moving a host\n\nA host takes no step by hand to move to this release.\n\n### Tools\n\n- sluice\n")
}

/// sluice's release as GitHub lists it, its body the notes of
/// `github-release`.
fn sluice_release(version: &str, notes: NotesAnswer) -> Listed {
    Listed {
        tag: format!("v{version}"),
        version: version.into(),
        date: Some("2026-11-30T10:02:00Z".into()),
        link: format!("https://github.com/boomdrivedev/sluice/releases/tag/v{version}"),
        prerelease: Some(false),
        withdrawn: false,
        notes: Some(("github-release".into(), notes)),
        upstream_facts: BTreeMap::new(),
        breaking: vec![],
        breaking_unread: vec![],
    }
}

/// The report of a flake that pins sluice at 0.97.2, from GitHub's
/// listing of `releases`.
fn sluice_report(releases: Vec<Listed>) -> Report {
    let r = reading(
        vec![dependency(
            "boomdrivedev",
            "sluice",
            vec![declared(
                "flake.lock#/nodes/sluice",
                Pin::Known("0.97.2".into()),
                "sluice",
                None,
            )],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("boomdrivedev", "sluice"),
        vec![Answered {
            lookup: "github".into(),
            notes_lookup: Some("github-release".into()),
            listing: Listing::Listed(releases),
            asked_at: "2026-10-17T08:00:00Z".into(),
            held: None,
        }],
    );
    derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    )
}

/// Each newer release's version and `host_steps`, newest first.
fn host_steps_of(report: &Report, identity: &str) -> Vec<(String, Option<HostSteps>)> {
    find(report, identity)
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .map(|r| (r.version.clone(), r.host_steps.clone()))
        .collect()
}

fn named(version: &str, lookup: &str, step: &str) -> NamedStep {
    NamedStep {
        version: version.into(),
        lookup: lookup.into(),
        step: step.into(),
    }
}

fn span(releases: &[&str], named: Vec<NamedStep>, unread: Vec<UnreadNotes>) -> Option<HostSteps> {
    Some(HostSteps {
        releases: releases.iter().map(|v| v.to_string()).collect(),
        named,
        unread,
    })
}

/// A step that 0.97.5's notes name is carried by 0.97.5 and by 0.98.0,
/// whose own notes name none, with the release and the notes lookup that
/// name it; a step the pin's own notes name is in no span, and no
/// release's facts name a step.
#[test]
fn steps_since_the_pin_a_step_named_before_the_newest() {
    let report = sluice_report(vec![
        sluice_release("0.97.2", notes_naming("A step the pin already took.")),
        sluice_release("0.97.5", notes_naming(MOVE_QUEUE)),
        sluice_release("0.98.0", naming_no_step()),
    ]);
    let step = || vec![named("0.97.5", "github-release", MOVE_QUEUE)];
    assert_eq!(
        host_steps_of(&report, "pkg:github/boomdrivedev/sluice"),
        vec![
            ("0.98.0".into(), span(&["0.97.5", "0.98.0"], step(), vec![])),
            ("0.97.5".into(), span(&["0.97.5"], step(), vec![])),
        ]
    );
    for release in find(&report, "pkg:github/boomdrivedev/sluice")
        .newer
        .as_ref()
        .unwrap()
    {
        let facts = serde_json::to_string(&release.facts).unwrap();
        assert!(!facts.contains("queue.toml"), "{facts}");
        assert!(release.upstream_facts.is_empty());
    }
}

/// Where no release since the pin names a step, each carries its span
/// with no step and no unread notes.
#[test]
fn steps_since_the_pin_none() {
    let report = sluice_report(vec![
        sluice_release("0.97.5", naming_no_step()),
        sluice_release("0.98.0", text("### Tools\n\n- sluice\n")),
    ]);
    assert_eq!(
        host_steps_of(&report, "pkg:github/boomdrivedev/sluice"),
        vec![
            ("0.98.0".into(), span(&["0.97.5", "0.98.0"], vec![], vec![])),
            ("0.97.5".into(), span(&["0.97.5"], vec![], vec![])),
        ]
    );
}

/// A prerelease the report leaves out still gives its steps to each newer
/// release it comes before.
#[test]
fn steps_since_the_pin_a_prerelease_left_out() {
    let r = reading(
        vec![dependency(
            "acme",
            "ui",
            vec![declared("a", Pin::Known("1.0.0".into()), "ui", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "ui"),
        listed(vec![
            release(
                "1.1.0-rc.1",
                true,
                notes_naming("Rename ui.toml to acme.toml."),
            ),
            release("1.1.0", false, naming_no_step()),
        ]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    assert_eq!(find(&report, "pkg:github/acme/ui").prereleases_left_out, 1);
    assert_eq!(
        host_steps_of(&report, "pkg:github/acme/ui"),
        vec![(
            "1.1.0".into(),
            span(
                &["1.1.0-rc.1", "1.1.0"],
                vec![named(
                    "1.1.0-rc.1",
                    "fixture-notes",
                    "Rename ui.toml to acme.toml."
                )],
                vec![],
            )
        )]
    );
}

/// A release undecided against the pin carries no `host_steps`, and its
/// step is in no newer release's; nor does the newest release of an
/// unknown pin carry any.
#[test]
fn steps_since_the_pin_an_undecided_release_in_none() {
    let cal = |pin: Pin| {
        reading(
            vec![dependency(
                "acme",
                "cal",
                vec![declared("c", pin, "cal", None)],
            )],
            "",
        )
    };
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("acme", "cal"),
        listed(vec![
            release(
                "2026.10",
                false,
                notes_naming("Move cal.toml to acme.toml."),
            ),
            release("1.1.0", false, naming_no_step()),
        ]),
    );
    let report = derive(
        &cal(Pin::Known("1.0.0".into())),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let dependency = find(&report, "pkg:github/acme/cal");
    assert_eq!(dependency.undecided[0].version, "2026.10");
    assert_eq!(dependency.undecided[0].host_steps, None);
    assert_eq!(
        host_steps_of(&report, "pkg:github/acme/cal"),
        vec![("1.1.0".into(), span(&["1.1.0"], vec![], vec![]))]
    );

    let report = derive(
        &cal(Pin::Unknown("no version in the lock".into())),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let newest = find(&report, "pkg:github/acme/cal")
        .newest
        .as_ref()
        .unwrap();
    assert_eq!(newest.host_steps, None);
}

/// A step past the portion of notes asked for is still named: the steps
/// are read from the notes whole.
#[test]
fn steps_since_the_pin_a_portion_never_hides_one() {
    let long: String = (0..200)
        .map(|n| format!("- A fix, the {n}th of this release.\n"))
        .collect();
    let notes = format!("### Bug Fixes\n\n{long}\n### Moving a host\n\n- {MOVE_QUEUE}\n");
    let r = reading(
        vec![dependency(
            "boomdrivedev",
            "sluice",
            vec![declared("s", Pin::Known("0.97.2".into()), "sluice", None)],
        )],
        "",
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("boomdrivedev", "sluice"),
        listed(vec![release("0.98.0", false, text(&notes))]),
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(Some(1000)),
    );
    let release = &find(&report, "pkg:github/boomdrivedev/sluice")
        .newer
        .as_ref()
        .unwrap()[0];
    let given = release.notes[0].text.as_deref().unwrap();
    assert_eq!(release.notes[0].whole, Some(false));
    assert!(!given.contains("Moving a host"));
    assert_eq!(
        release.host_steps,
        span(
            &["0.98.0"],
            vec![named("0.98.0", "fixture-notes", MOVE_QUEUE)],
            vec![],
        )
    );
}

/// Notes that a lookup could not read in a release since the pin are named
/// in each later release's span, with the lookup and the reason, never read
/// as no step; and the later release is still reported with its own notes.
#[test]
fn fifty_five_unread_notes_in_the_span_are_named() {
    let report = sluice_report(vec![
        sluice_release("0.97.5", NotesAnswer::Unread("HTTP 502".into())),
        sluice_release("0.98.0", naming_no_step()),
    ]);
    let newer = find(&report, "pkg:github/boomdrivedev/sluice")
        .newer
        .as_ref()
        .unwrap();
    let newest = &newer[0];
    assert_eq!(newest.version, "0.98.0");
    assert_eq!(
        newest.host_steps,
        span(
            &["0.97.5", "0.98.0"],
            vec![],
            vec![UnreadNotes {
                version: "0.97.5".into(),
                lookup: "github-release".into(),
                reason: "HTTP 502".into(),
            }],
        )
    );
    assert_eq!(
        (newest.notes[0].lookup.as_str(), newest.notes[0].state),
        ("github-release", "text")
    );
    assert_eq!(newer[1].version, "0.97.5");
    assert_eq!(newer[1].notes[0].reason.as_deref(), Some("HTTP 502"));
}

/// lodash, pinned at 4.17.20.
fn lodash() -> Dependency {
    dependency_of(
        "pkg:npm/lodash",
        vec![declared(
            "package-lock.json#/packages/a",
            Pin::Known("4.17.20".into()),
            "lodash",
            None,
        )],
    )
}

/// npm's three releases of lodash.
fn lodash_releases() -> Vec<Listed> {
    ["4.17.19", "4.17.20", "4.17.21"]
        .into_iter()
        .map(|v| release(v, false, text("a fix\n")))
        .collect()
}

/// npm listed three releases of lodash yesterday and is unreached for it
/// today: lodash is unread naming the failure, its newer releases those of
/// yesterday's listing, and its npm lookup gives today's failure with
/// yesterday's listing beside it.
#[test]
fn sixty_four_the_report_gives_yesterdays_answer_beside_todays_failure() {
    let r = reading(vec![lodash()], "");
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![Answered {
            lookup: "npm".into(),
            notes_lookup: None,
            listing: Listing::Unreached("HTTP 502".into()),
            asked_at: "2026-12-08T09:00:00Z".into(),
            held: Some(HeldAnswer {
                asked_at: "2026-12-07T09:00:00Z".into(),
                pin: Some("4.17.20".into()),
                notes_lookup: None,
                releases: lodash_releases(),
            }),
        }],
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let lodash = find(&report, "pkg:npm/lodash");
    assert_eq!(
        lodash.status,
        Status::Unread {
            reason: "npm: HTTP 502".into()
        }
    );
    let newer: Vec<&str> = lodash
        .newer
        .as_ref()
        .unwrap()
        .iter()
        .map(|r| r.version.as_str())
        .collect();
    assert_eq!(newer, vec!["4.17.21"]);
    assert_eq!(
        serde_json::to_value(&lodash.lookups).unwrap(),
        serde_json::json!([{
            "lookup": "npm", "answer": "unreached", "reason": "HTTP 502",
            "asked_at": "2026-12-08T09:00:00Z",
            "held": {"asked_at": "2026-12-07T09:00:00Z", "releases": 3}
        }])
    );
}

/// A dependency of a tier not asked is reported from npm's answer held for
/// it: read, its newer releases those of the answer, and its npm lookup
/// giving the answer's time.
#[test]
fn sixty_four_the_report_gives_a_held_answer_of_a_tier_not_asked() {
    let r = reading(vec![lodash()], "");
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![Answered {
            lookup: "npm".into(),
            notes_lookup: None,
            listing: Listing::Listed(lodash_releases()),
            asked_at: "2026-12-07T09:00:00Z".into(),
            held: None,
        }],
    );
    let report = derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    );
    let lodash = find(&report, "pkg:npm/lodash");
    assert_eq!(lodash.status, Status::Read);
    assert_eq!(lodash.newer.as_ref().unwrap()[0].version, "4.17.21");
    assert_eq!(lodash.lookups[0].asked_at, "2026-12-07T09:00:00Z");
    assert_eq!(lodash.lookups[0].held, None);
}

/// Each tier says whether this run asked it, when its newest and last
/// complete scans began, whether it is due and when it falls due; and the
/// report names its held state.
#[test]
fn seventeen_each_tier_says_how_it_was_scanned() {
    let r = reading(
        vec![lodash()],
        "[tiers.favorites]\ncadence = \"1d\"\nidentities = [\"pkg:npm/lodash\"]\n",
    );
    let mut held = Held::default();
    held.identities
        .entry("pkg:npm/lodash".to_string())
        .or_default()
        .scans
        .record("2026-12-08T09:00:00Z", true);
    let account = HeldReport {
        place: Some("headwater_local".into()),
        drive: Some("local".into()),
        store: Some("headwater_local".into()),
        repository: Some("boomdrivedev/headwater".into()),
        read: true,
        written: false,
        reason: Some("Permission denied (os error 13)".into()),
    };
    let run = RunAccount {
        tiers: tiers(&r, &held, "2026-12-08T10:00:00Z"),
        asked: BTreeSet::new(),
        held: account.clone(),
        acknowledgements: vec![],
        held_back: BTreeMap::new(),
        missing_files: BTreeMap::new(),
        release_advisories: BTreeMap::new(),
    };
    let options = Options {
        asked_at: "2026-12-08T10:00:00Z".into(),
        ..options(None)
    };
    let report = derive(&r, &BTreeMap::new(), &BTreeMap::new(), &run, &options);
    assert_eq!(report.held, account);
    let favorites = &report.tiers[0];
    assert_eq!(favorites.name, "favorites");
    assert!(!favorites.asked);
    assert_eq!(
        favorites.newest_scan.as_deref(),
        Some("2026-12-08T09:00:00Z")
    );
    assert_eq!(
        favorites.last_complete_scan.as_deref(),
        Some("2026-12-08T09:00:00Z")
    );
    assert!(!favorites.due);
    assert_eq!(favorites.due_at.as_deref(), Some("2026-12-09T09:00:00Z"));
    let form = serde_json::to_value(&report).unwrap();
    assert_eq!(
        form["held"],
        serde_json::json!({"place": "headwater_local", "drive": "local", "store": "headwater_local", "repository": "boomdrivedev/headwater", "read": true, "written": false, "reason": "Permission denied (os error 13)"})
    );
}

/// The JSON of a tier gives its cadence as a number of seconds, in a field
/// that names the unit, and no text of it.
#[test]
fn a_tiers_cadence_in_json_is_seconds() {
    let tier_of = |config: &str| {
        let report = derive(
            &reading(vec![lodash()], config),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &RunAccount::default(),
            &options(None),
        );
        serde_json::to_value(&report).unwrap()["tiers"][0].clone()
    };
    let favorites =
        tier_of("[tiers.favorites]\ncadence = \"1d\"\nidentities = [\"pkg:npm/lodash\"]\n");
    for (tier, name, seconds) in [
        (favorites, "favorites", 86400),
        (tier_of(""), "default", 604800),
    ] {
        assert_eq!(tier["name"], name);
        assert_eq!(tier["cadence_seconds"], seconds, "{name}");
        assert_eq!(tier.get("cadence"), None, "{name}");
    }
}

/// A person's word `word` on lodash's `version`, given by `by` at `at`.
fn ack(version: &str, word: Word, by: &str, at: &str) -> Acknowledgement {
    Acknowledgement {
        repository: "boomdrivedev/headwater".into(),
        identity: "pkg:npm/lodash".into(),
        version: version.into(),
        word,
        by: by.into(),
        at: at.into(),
    }
}

/// The report of lodash, pinned at `pin`, of npm's `versions`, the last
/// of `withdrawn` marked withdrawn, with the acknowledgements `given`.
fn acknowledged_report(
    pin: &str,
    versions: &[&str],
    withdrawn: &[&str],
    given: Vec<Acknowledgement>,
    advised: Vec<AdvisoryAnswered>,
    disregard: bool,
) -> headwater_core::report::DependencyReport {
    let mut lodash = lodash();
    lodash.declarations[0].pin = Pin::Known(pin.into());
    let r = reading(vec![lodash], "");
    let releases = versions
        .iter()
        .map(|v| Listed {
            withdrawn: withdrawn.contains(v),
            ..release(v, false, text("a fix\n"))
        })
        .collect();
    let identity = Identity::parse("pkg:npm/lodash").unwrap();
    let answers = BTreeMap::from([(identity.clone(), listed(releases))]);
    let advisories = BTreeMap::from([(identity, advised)]);
    let run = RunAccount {
        acknowledgements: given,
        ..RunAccount::default()
    };
    let options = Options {
        disregard_acknowledgements: disregard,
        ..options(None)
    };
    find(
        &derive(&r, &answers, &advisories, &run, &options),
        "pkg:npm/lodash",
    )
    .clone()
}

/// The versions a dependency's report holds newer than its pin, each with
/// its skipped mark.
fn held_newer(report: &headwater_core::report::DependencyReport) -> Vec<(String, bool)> {
    report
        .newer
        .iter()
        .flatten()
        .map(|r| (r.version.clone(), r.skipped))
        .collect()
}

/// lodash pinned at 4.17.20, 4.17.21 dismissed, and npm listing 4.17.22:
/// the report holds 4.17.22 and not 4.17.21, and counts one release left
/// out by acknowledgements.
#[test]
fn twenty_one_a_dismissed_release_is_left_out() {
    let lodash = acknowledged_report(
        "4.17.20",
        &["4.17.20", "4.17.21", "4.17.22"],
        &[],
        vec![ack(
            "4.17.21",
            Word::Dismissed,
            "Ada",
            "2026-12-10T09:00:00Z",
        )],
        vec![],
        false,
    );
    assert_eq!(held_newer(&lodash), vec![("4.17.22".to_string(), false)]);
    assert_eq!(lodash.left_out_by_acknowledgements, 1);
}

/// 4.17.21 skipped: with no newer release, the report holds none of
/// lodash's and counts one left out; with 4.17.22 listed, it holds both,
/// 4.17.21 marked skipped; with 4.17.22 listed withdrawn and nothing
/// newer, it holds 4.17.22 with its withdrawn mark and leaves out 4.17.21.
#[test]
fn twenty_one_a_skipped_release_waits_for_a_newer_one() {
    let skipped = || vec![ack("4.17.21", Word::Skipped, "Ada", "2026-12-10T09:00:00Z")];

    let alone = acknowledged_report("4.17.20", &["4.17.21"], &[], skipped(), vec![], false);
    assert_eq!(held_newer(&alone), vec![]);
    assert_eq!(alone.left_out_by_acknowledgements, 1);

    let newer = acknowledged_report(
        "4.17.20",
        &["4.17.21", "4.17.22"],
        &[],
        skipped(),
        vec![],
        false,
    );
    assert_eq!(
        held_newer(&newer),
        vec![
            ("4.17.22".to_string(), false),
            ("4.17.21".to_string(), true)
        ]
    );
    assert_eq!(newer.left_out_by_acknowledgements, 0);

    let withdrawn = acknowledged_report(
        "4.17.20",
        &["4.17.21", "4.17.22"],
        &["4.17.22"],
        skipped(),
        vec![],
        false,
    );
    assert_eq!(held_newer(&withdrawn), vec![("4.17.22".to_string(), false)]);
    assert!(withdrawn.newer.as_ref().unwrap()[0].withdrawn);
    assert_eq!(withdrawn.left_out_by_acknowledgements, 1);
}

/// An advisory names lodash's pin 4.17.20, and 4.17.21, which fixes it, is
/// dismissed: the report leaves out 4.17.21, and gives lodash as
/// affected, naming the advisory.
#[test]
fn twenty_two_an_acknowledgement_never_hides_an_advisory() {
    let lodash = acknowledged_report(
        "4.17.20",
        &["4.17.21"],
        &[],
        vec![ack(
            "4.17.21",
            Word::Dismissed,
            "Ada",
            "2026-12-10T09:00:00Z",
        )],
        vec![osv("4.17.20", Advisories::Read(vec![ghsa_35jh(None)]))],
        false,
    );
    assert_eq!(held_newer(&lodash), vec![]);
    assert_eq!(
        lodash.advisories.status,
        AdvisoriesStatus::Read { affected: true }
    );
    assert_eq!(lodash.advisories.named[0].advisory, "GHSA-35jh-r3h4-6jhm");
    assert_eq!(lodash.pin.version.as_deref(), Some("4.17.20"));
}

/// 4.17.21 dismissed, and a report that disregards every acknowledgement:
/// it holds 4.17.21, counts none left out, and still gives the dismissal.
#[test]
fn twenty_three_a_report_that_disregards_every_acknowledgement() {
    let lodash = acknowledged_report(
        "4.17.20",
        &["4.17.21", "4.17.22"],
        &[],
        vec![
            ack("4.17.21", Word::Dismissed, "Ada", "2026-12-10T09:00:00Z"),
            ack("4.17.22", Word::Skipped, "Ada", "2026-12-10T09:01:00Z"),
        ],
        vec![],
        true,
    );
    assert_eq!(
        held_newer(&lodash),
        vec![
            ("4.17.22".to_string(), false),
            ("4.17.21".to_string(), false)
        ]
    );
    assert_eq!(lodash.left_out_by_acknowledgements, 0);
    assert_eq!(lodash.acknowledgements.len(), 2);
}

/// 4.17.21 was dismissed, and lodash's pin moved to 4.17.22: the report
/// gives lodash with the dismissal of 4.17.21, who gave it and when; and
/// a dismissal withdrawn stays readable beside its withdrawal.
#[test]
fn twenty_four_every_acknowledgement_stays_readable() {
    let moved = acknowledged_report(
        "4.17.22",
        &["4.17.22", "4.17.23"],
        &[],
        vec![ack(
            "4.17.21",
            Word::Dismissed,
            "Ada <ada@example.com>",
            "2026-12-10T09:00:00Z",
        )],
        vec![],
        false,
    );
    assert_eq!(
        serde_json::to_value(&moved.acknowledgements).unwrap(),
        serde_json::json!([{"version": "4.17.21", "word": "dismissed",
                            "by": "Ada <ada@example.com>", "at": "2026-12-10T09:00:00Z"}])
    );
    assert_eq!(moved.left_out_by_acknowledgements, 0);

    let taken_back = acknowledged_report(
        "4.17.20",
        &["4.17.21"],
        &[],
        vec![
            ack("4.17.21", Word::Withdrawn, "Ada", "2026-12-10T10:00:00Z"),
            ack("4.17.21", Word::Dismissed, "Ada", "2026-12-10T09:00:00Z"),
        ],
        vec![],
        false,
    );
    assert_eq!(
        held_newer(&taken_back),
        vec![("4.17.21".to_string(), false)]
    );
    let words: Vec<Word> = taken_back.acknowledgements.iter().map(|a| a.word).collect();
    assert_eq!(words, vec![Word::Dismissed, Word::Withdrawn]);
}

/// A word on one of lodash's releases.
fn word_given() -> impl Strategy<Value = Acknowledgement> {
    (
        prop::sample::select(vec!["4.17.21", "4.17.22", "4.17.23"]),
        prop::sample::select(vec![Word::Dismissed, Word::Skipped, Word::Withdrawn]),
        prop::sample::select(vec!["Ada", "Grace"]),
        prop::sample::select(vec!["2026-12-10T09:00:00Z", "2026-12-10T10:00:00Z"]),
    )
        .prop_map(|(version, word, by, at)| ack(version, word, by, at))
}

proptest! {
    /// Acknowledgements given in any order, a dismissal withdrawn among
    /// them, decide the report alike: the same releases held, the same
    /// marks, the same count left out, and every acknowledgement given
    /// oldest first.
    #[test]
    fn sixty_acknowledgements_in_either_order_decide_alike(
        given in prop::collection::vec(word_given(), 0..6)
            .prop_flat_map(|given| (Just(given.clone()), Just(given).prop_shuffle())),
    ) {
        let (one, other) = given;
        let mut one = one;
        one.push(ack("4.17.22", Word::Dismissed, "Ada", "2026-12-10T08:00:00Z"));
        one.push(ack("4.17.22", Word::Withdrawn, "Ada", "2026-12-10T08:30:00Z"));
        let mut other = other;
        other.insert(0, ack("4.17.22", Word::Withdrawn, "Ada", "2026-12-10T08:30:00Z"));
        other.push(ack("4.17.22", Word::Dismissed, "Ada", "2026-12-10T08:00:00Z"));
        let report = |given: Vec<Acknowledgement>| {
            acknowledged_report(
                "4.17.20",
                &["4.17.21", "4.17.22", "4.17.23"],
                &[],
                given,
                vec![],
                false,
            )
        };
        prop_assert_eq!(report(one), report(other));
    }
}

const SCHEMAS_AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
const STABLE_HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";
const BETA_ONLY: &str = "9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5";

/// The schema sets on their branch `stable`.
const ON_STABLE: &str =
    "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n";

/// The schema sets declared in `flake.lock` and `devenv.lock`, each lock
/// recording the commit given, and `stable`'s head as the branch lookup
/// lists it, its message naming no step.
fn schemas_report(commits: [&str; 2]) -> Report {
    let declarations = ["flake.lock#/nodes/schemas", "devenv.lock#/nodes/schemas"]
        .into_iter()
        .zip(commits)
        .map(|(location, commit)| Declaration {
            revision: Some(commit.into()),
            tag_scheme: None,
            ..declared(
                location,
                Pin::Unknown(format!("the input names the revision {commit}, not a tag")),
                "schemas",
                None,
            )
        })
        .collect();
    let r = reading(
        vec![dependency("boomdrivedev", "schemas", declarations)],
        ON_STABLE,
    );
    let head = Listed {
        tag: STABLE_HEAD.into(),
        version: STABLE_HEAD.into(),
        date: Some("2026-12-11T18:04:00Z".into()),
        link: format!("https://github.com/boomdrivedev/schemas/commit/{STABLE_HEAD}"),
        prerelease: Some(false),
        withdrawn: false,
        notes: Some((
            "branch".into(),
            text("control-plane-v1.9.0 (archive sha256:dba0c4f8)"),
        )),
        upstream_facts: BTreeMap::new(),
        breaking: vec![],
        breaking_unread: vec![],
    };
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("boomdrivedev", "schemas"),
        vec![Answered {
            lookup: "branch".into(),
            notes_lookup: Some("branch".into()),
            listing: Listing::Listed(vec![head]),
            asked_at: "2026-12-11T19:00:00Z".into(),
            held: None,
        }],
    );
    derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    )
}

#[test]
fn branch_pin_report_a_pin_behind_the_head_is_offered_the_head() {
    let report = schemas_report([SCHEMAS_AT, SCHEMAS_AT]);
    let schemas = find(&report, "pkg:github/boomdrivedev/schemas");
    assert_eq!(schemas.pin.version.as_deref(), Some(SCHEMAS_AT));
    assert_eq!(
        newer(&report, "pkg:github/boomdrivedev/schemas"),
        vec![(STABLE_HEAD.to_string(), Level::Undecided)]
    );
    assert_eq!(
        host_steps_of(&report, "pkg:github/boomdrivedev/schemas"),
        vec![(
            STABLE_HEAD.to_string(),
            span(&[STABLE_HEAD], vec![], vec![])
        )]
    );
    assert!(schemas.undecided.is_empty());
}

#[test]
fn branch_pin_report_a_pin_at_the_head_has_nothing_newer() {
    let report = schemas_report([STABLE_HEAD, STABLE_HEAD]);
    let schemas = find(&report, "pkg:github/boomdrivedev/schemas");
    assert_eq!(schemas.newer, Some(vec![]));
    assert!(schemas.undecided.is_empty());
}

#[test]
fn branch_pin_report_a_pin_off_the_branch_is_offered_the_head() {
    let report = schemas_report([BETA_ONLY, BETA_ONLY]);
    assert_eq!(
        newer(&report, "pkg:github/boomdrivedev/schemas"),
        vec![(STABLE_HEAD.to_string(), Level::Undecided)]
    );
}

#[test]
fn branch_pin_report_two_commits_give_null() {
    let report = schemas_report([SCHEMAS_AT, STABLE_HEAD]);
    let schemas = find(&report, "pkg:github/boomdrivedev/schemas");
    let why = schemas.pin.unknown.as_deref().unwrap();
    assert!(
        why.contains(SCHEMAS_AT) && why.contains(STABLE_HEAD),
        "{why}"
    );
    assert_eq!(schemas.newer, None);
}

/// left-pad, pinned at 1.2.0 with 1.3.0 listed, as the repository's
/// `[updates] ignore` sees it, with lodash beside it.
fn left_pad_report(config: &str) -> Report {
    let r = reading(
        vec![
            dependency_of(
                "pkg:npm/left-pad",
                vec![declared(
                    "package-lock.json#/packages/node_modules~1left-pad",
                    Pin::Known("1.2.0".into()),
                    "left-pad",
                    None,
                )],
            ),
            lodash(),
        ],
        config,
    );
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::parse("pkg:npm/left-pad").unwrap(),
        listed(vec![
            release("1.2.0", false, text("the pin's own")),
            release("1.3.0", false, text("a feature")),
        ]),
    );
    answers.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        listed(lodash_releases()),
    );
    derive(
        &r,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(None),
    )
}

/// A dependency `[updates] ignore` names is marked, and keeps its tier, its
/// lookups and every newer release, since the pin alone decides what is new.
#[test]
fn takes_report_an_ignored_package_is_reported_whole() {
    let report = left_pad_report("[updates]\nignore = [\"pkg:npm/left-pad\"]\n");
    let left_pad = find(&report, "pkg:npm/left-pad");
    assert!(left_pad.ignored);
    assert_eq!(left_pad.tier.as_deref(), Some("default"));
    assert_eq!(left_pad.status, Status::Read);
    assert_eq!(
        newer(&report, "pkg:npm/left-pad"),
        vec![("1.3.0".to_string(), Level::Minor)]
    );
    let json = serde_json::to_value(&report).unwrap();
    let dependencies = json["tiers"][0]["dependencies"].as_array().unwrap();
    let marked = dependencies
        .iter()
        .find(|d| d["identity"] == "pkg:npm/left-pad")
        .unwrap();
    assert_eq!(marked["ignored"], true);
    let unignored = left_pad_report("");
    let mut whole = find(&unignored, "pkg:npm/left-pad").clone();
    whole.ignored = true;
    assert_eq!(&whole, left_pad);
}

/// A dependency no entry names is taken.
#[test]
fn takes_report_a_package_no_entry_names_is_taken() {
    let report = left_pad_report("[updates]\nignore = [\"pkg:npm/left-pad\"]\n");
    let lodash = find(&report, "pkg:npm/lodash");
    assert!(!lodash.ignored);
    let json = serde_json::to_value(&report).unwrap();
    let dependencies = json["tiers"][0]["dependencies"].as_array().unwrap();
    let taken = dependencies
        .iter()
        .find(|d| d["identity"] == "pkg:npm/lodash")
        .unwrap();
    assert_eq!(taken["ignored"], false);
}

/// The line of a breaking change as the family's notes give it.
const RENAMED: &str = "**queue**: Rename queue.toml to sluice.toml";

/// Notes whose section of breaking changes holds `line`.
fn notes_breaking(line: &str) -> NotesAnswer {
    text(&format!(
        "### Breaking changes\n\n- {line}\n\n### Features\n\n- **queue**: Add a pool\n"
    ))
}

/// The reading of a flake that pins sluice at `pin`.
fn sluice_at(pin: &str) -> Reading {
    let pin = Pin::Known(pin.into());
    let declared = declared("flake.lock#/nodes/sluice", pin, "sluice", None);
    reading(
        vec![dependency("boomdrivedev", "sluice", vec![declared])],
        "",
    )
}

/// timber's one release of sluice, `version`, beside the versions that it
/// says hold a breaking change, each with its notes, and those of which it
/// could not read it, each with why.
fn timbers(
    version: &str,
    breaking: &[(&str, NotesAnswer)],
    unread: &[(&str, &str)],
) -> BTreeMap<Identity, Vec<Answered>> {
    let listed = Listed {
        prerelease: None,
        notes: Some(("timber".into(), naming_no_step())),
        breaking: breaking
            .iter()
            .map(|(version, notes)| BreakingVersion {
                version: version.to_string(),
                notes: Some(notes.clone()),
            })
            .collect(),
        breaking_unread: unread
            .iter()
            .map(|(version, reason)| UnreadVersion {
                version: version.to_string(),
                reason: reason.to_string(),
            })
            .collect(),
        ..sluice_release(version, NotesAnswer::WroteNothing)
    };
    let answered = Answered {
        lookup: "timber".into(),
        notes_lookup: Some("timber".into()),
        listing: Listing::Listed(vec![listed]),
        asked_at: "2026-10-17T08:00:00Z".into(),
        held: None,
    };
    [(Identity::github("boomdrivedev", "sluice"), vec![answered])].into()
}

/// The report of `reading`, from `answers` as a run hands them on.
fn run_of(
    reading: &Reading,
    mut answers: BTreeMap<Identity, Vec<Answered>>,
    notes: Option<usize>,
) -> headwater_core::report::DependencyReport {
    let held_back = hold_back(reading, &mut answers);
    let run = RunAccount {
        held_back,
        ..RunAccount::default()
    };
    let report = derive(reading, &answers, &BTreeMap::new(), &run, &options(notes));
    find(&report, "pkg:github/boomdrivedev/sluice").clone()
}

/// The one release newer than sluice's pin at `pin`, where timber lists
/// `version`, and each of `breaking` holds a breaking change.
fn newer_sluice(
    pin: &str,
    version: &str,
    breaking: &[(&str, NotesAnswer)],
) -> headwater_core::report::ReleaseReport {
    let sluice = run_of(&sluice_at(pin), timbers(version, breaking, &[]), None);
    let [release] = sluice.newer.as_deref().unwrap() else {
        panic!("{:?}", sluice.newer)
    };
    release.clone()
}

/// The breaking change of `version`, with its lines.
fn change(version: &str, lines: &[&str]) -> BreakingChange {
    BreakingChange {
        version: version.into(),
        lookup: "timber".into(),
        lines: lines.iter().map(|l| l.to_string()).collect(),
        unread: None,
    }
}

#[test]
fn breaking_report_under_a_minor_number() {
    let release = newer_sluice("0.97.2", "0.98.0", &[("0.98.0", notes_breaking(RENAMED))]);
    assert_eq!(release.level, Level::Major);
    assert_eq!(release.facts["level"], "major");
    assert_eq!(release.breaking_changes, [change("0.98.0", &[RENAMED])]);
}

#[test]
fn breaking_report_in_a_version_between() {
    let release = newer_sluice("0.97.2", "0.97.6", &[("0.97.5", notes_breaking(RENAMED))]);
    assert_eq!(release.level, Level::Major);
    assert_eq!(release.breaking_changes, [change("0.97.5", &[RENAMED])]);
}

#[test]
fn breaking_report_the_pin_is_past() {
    let release = newer_sluice("0.97.5", "0.97.6", &[("0.97.5", notes_breaking(RENAMED))]);
    assert_eq!(release.level, Level::Patch);
    assert_eq!(release.breaking_changes, []);
}

#[test]
fn breaking_report_no_version_says() {
    let release = newer_sluice("0.97.2", "0.98.0", &[]);
    assert_eq!(release.level, Level::Minor);
    let json = serde_json::to_value(&release).unwrap();
    assert_eq!(json["breaking_changes"], serde_json::json!([]));
}

#[test]
fn breaking_report_a_major_number_with_no_break() {
    assert_eq!(newer_sluice("1.4.2", "2.0.0", &[]).level, Level::Major);
}

#[test]
fn breaking_report_a_prerelease() {
    let release = newer_sluice(
        "0.98.0-pre.1",
        "0.98.0-pre.2",
        &[("0.98.0-pre.2", notes_breaking(RENAMED))],
    );
    assert_eq!((release.level, release.prerelease), (Level::Major, true));
}

/// Each version since the pin, oldest first whatever the order given, and
/// apart from the release's facts.
#[test]
fn breaking_report_two_since_the_pin() {
    let dropped = "**cli**: Drop --all";
    let release = newer_sluice(
        "0.97.2",
        "0.98.0",
        &[
            ("0.98.0", notes_breaking(dropped)),
            ("0.90.0", notes_breaking("**cli**: Drop --none")),
            ("0.97.5", notes_breaking(RENAMED)),
        ],
    );
    assert_eq!(
        release.breaking_changes,
        [change("0.97.5", &[RENAMED]), change("0.98.0", &[dropped])]
    );
    let facts = serde_json::to_string(&(&release.facts, &release.upstream_facts)).unwrap();
    assert!(!facts.contains("queue.toml"), "{facts}");
}

#[test]
fn breaking_report_a_portion_never_hides_a_line() {
    let long = text(&format!(
        "{}### Breaking changes\n\n- {RENAMED}\n",
        "a line of prose\n".repeat(100)
    ));
    let mut answers = timbers("0.98.0", &[("0.98.0", long.clone())], &[]);
    let answered = &mut answers.values_mut().next().unwrap()[0];
    let Listing::Listed(listed) = &mut answered.listing else {
        panic!("not listed")
    };
    listed[0].notes = Some(("timber".into(), long));
    let sluice = run_of(&sluice_at("0.97.2"), answers, Some(1000));
    let release = &sluice.newer.unwrap()[0];
    assert_eq!(release.notes[0].whole, Some(false));
    assert_eq!(release.breaking_changes, [change("0.98.0", &[RENAMED])]);
}

#[test]
fn breaking_report_notes_unread() {
    let why = "no checkout on this host has named boomdrivedev/sluice";
    let unread = NotesAnswer::Unread(why.into());
    let release = newer_sluice("0.97.2", "0.98.0", &[("0.97.5", unread)]);
    assert_eq!(release.level, Level::Major);
    let unread = BreakingChange {
        unread: Some(why.into()),
        ..change("0.97.5", &[])
    };
    assert_eq!(release.breaking_changes, [unread]);
}

#[test]
fn breaking_report_notes_that_name_none() {
    for notes in [
        text("### Features\n\n- A pool\n"),
        NotesAnswer::WroteNothing,
    ] {
        let release = newer_sluice("0.97.2", "0.98.0", &[("0.98.0", notes)]);
        assert_eq!(release.level, Level::Major);
        assert_eq!(release.breaking_changes, [change("0.98.0", &[])]);
    }
}

/// Why sluice at 0.97.2 is unread where timber lists 0.98.0 and could not
/// read `unread`.
fn unread_sluice(unread: &[(&str, &str)]) -> String {
    let answers = timbers("0.98.0", &[], unread);
    let sluice = run_of(&sluice_at("0.97.2"), answers, None);
    assert_eq!(sluice.newer, None);
    let Status::Unread { reason } = sluice.status else {
        panic!("{:?}", sluice.status)
    };
    reason
}

#[test]
fn breaking_unread_between_leaves_the_package_unread() {
    assert_eq!(
        unread_sluice(&[("0.97.5", "the store did not answer")]),
        "timber: 0.98.0 is not offered: timber could not say whether 0.97.5 holds a breaking \
         change: the store did not answer. You can also read what changed and move the pin by hand"
    );
}

/// One lost version at or before the pin, or after the release, holds
/// nothing back.
#[test]
fn breaking_unread_outside_the_span_changes_nothing() {
    let lost = "the store did not answer";
    let unread = [("0.90.0", lost), ("0.97.2", lost), ("0.99.0", lost)];
    let sluice = run_of(&sluice_at("0.97.2"), timbers("0.98.0", &[], &unread), None);
    assert_eq!(sluice.status, Status::Read);
    assert_eq!(sluice.newer.unwrap()[0].level, Level::Minor);
}

/// Reasons that differ in the version alone are given once; another is
/// given beside them.
#[test]
fn breaking_unread_gives_one_reason_for_many_versions() {
    let no_checkout = |v: &str| format!("the index of {v}: no checkout has named it");
    let why = unread_sluice(&[
        ("0.98.0", &no_checkout("0.98.0")),
        ("0.97.6", "the store did not answer"),
        ("0.97.5", &no_checkout("0.97.5")),
    ]);
    assert!(why.contains("0.97.5, 0.97.6 and 0.98.0 hold a"), "{why}");
    assert_eq!(why.matches("no checkout has named it").count(), 1, "{why}");
    assert_eq!(why.matches("the store did not answer").count(), 1, "{why}");
}

fn a_version() -> impl Strategy<Value = (u64, u64, u64)> {
    (0u64..3, 0u64..4, 0u64..4)
}

proptest! {
    /// Whatever the pin, the release and the versions said to hold a
    /// breaking change, the level is major where one of them is after the
    /// pin and up to the release, and the version rules' own otherwise.
    #[test]
    fn breaking_report_level_is_major_or_the_rules(
        pin in a_version(),
        release in a_version(),
        breaking in proptest::collection::vec(a_version(), 0..5),
    ) {
        prop_assume!(release > pin);
        let spelled = |(major, minor, patch): (u64, u64, u64)| format!("{major}.{minor}.{patch}");
        let named: Vec<String> = breaking.iter().map(|b| spelled(*b)).collect();
        let said: Vec<(&str, NotesAnswer)> = named
            .iter()
            .map(|v| (v.as_str(), NotesAnswer::WroteNothing))
            .collect();
        let given = newer_sluice(&spelled(pin), &spelled(release), &said);
        let reading = sluice_at(&spelled(pin));
        let rules = reading.rules(&reading.deps.dependencies[0]);
        let expected = if breaking.iter().any(|b| *b > pin && *b <= release) {
            Level::Major
        } else {
            rules.level(&spelled(pin), &spelled(release), false)
        };
        prop_assert_eq!(given.level, expected);
    }
}

/// Why timber could not read a version, in the cases below.
const LOST: &str = "the store did not answer";

/// sluice at 0.97.2, where timber lists 0.98.0, says that `breaking` hold a
/// breaking change, and could not read 0.97.5.
fn held_back_sluice(breaking: &[(&str, NotesAnswer)]) -> headwater_core::report::DependencyReport {
    let answers = timbers("0.98.0", breaking, &[("0.97.5", LOST)]);
    run_of(&sluice_at("0.97.2"), answers, None)
}

/// A version between that could not be read: the release stands apart from
/// the newer ones, at level undecided, with the version and why.
#[test]
fn held_back_report_gives_the_release_apart() {
    let sluice = held_back_sluice(&[]);
    assert!(matches!(sluice.status, Status::Unread { .. }));
    assert_eq!(sluice.newer, None);
    let json = serde_json::to_value(&sluice).unwrap();
    let held = &json["held_back"];
    assert_eq!(held["release"]["version"], "0.98.0");
    assert_eq!(held["release"]["level"], "undecided");
    assert_eq!(held["release"]["facts"]["level"], "undecided");
    assert_eq!(held["lookup"], "timber");
    assert_eq!(
        held["unread"],
        serde_json::json!([{"version": "0.97.5", "reason": LOST}])
    );
    assert_eq!(held["first_unread_at"], "2026-10-17T08:00:00Z");
}

/// Another version is known to break something: the level stays undecided,
/// and the change is given.
#[test]
fn held_back_report_is_undecided_beside_a_known_break() {
    let held = held_back_sluice(&[("0.97.6", notes_breaking(RENAMED))])
        .held_back
        .unwrap();
    assert_eq!(held.release.level, Level::Undecided);
    assert_eq!(held.release.facts["level"], "undecided");
    assert_eq!(
        held.release.breaking_changes,
        [change("0.97.6", &[RENAMED])]
    );
}

/// The last answer gave 0.98.0 as a minor, and timber cannot read of it
/// now: it stands among the newer ones alone.
#[test]
fn held_back_report_none_where_the_last_answer_gave_it() {
    let reading = sluice_at("0.97.2");
    let mut answers = timbers("0.98.0", &[], &[("0.98.0", LOST)]);
    let answered = &mut answers.values_mut().next().unwrap()[0];
    answered.held = Some(HeldAnswer {
        asked_at: "2026-10-17T07:00:00Z".into(),
        pin: Some("0.97.2".into()),
        notes_lookup: Some("timber".into()),
        releases: vec![sluice_release("0.98.0", NotesAnswer::WroteNothing)],
    });
    let sluice = run_of(&reading, answers, None);
    assert!(matches!(sluice.status, Status::Unread { .. }));
    assert_eq!(sluice.newer.unwrap()[0].level, Level::Minor);
    assert_eq!(sluice.held_back, None);
}

#[test]
fn held_back_report_none_where_every_version_is_read() {
    let sluice = run_of(&sluice_at("0.97.2"), timbers("0.98.0", &[], &[]), None);
    let json = serde_json::to_value(&sluice).unwrap();
    assert_eq!(json.get("held_back"), Some(&serde_json::Value::Null));
}

/// A person dismissed 0.98.0: the package is unread with the reason, and
/// the release is left out as any other dismissed one, unless the report
/// disregards every acknowledgement.
#[test]
fn held_back_report_none_for_a_dismissed_release() {
    let reading = sluice_at("0.97.2");
    let mut answers = timbers("0.98.0", &[], &[("0.97.5", LOST)]);
    let dismissal = Acknowledgement {
        identity: "pkg:github/boomdrivedev/sluice".into(),
        ..ack("0.98.0", Word::Dismissed, "Ada", "2026-10-17T07:00:00Z")
    };
    let run = RunAccount {
        held_back: hold_back(&reading, &mut answers),
        acknowledgements: vec![dismissal],
        ..RunAccount::default()
    };
    for (disregard, left_out) in [(false, 1), (true, 0)] {
        let options = Options {
            disregard_acknowledgements: disregard,
            ..options(None)
        };
        let report = derive(&reading, &answers, &BTreeMap::new(), &run, &options);
        let sluice = find(&report, "pkg:github/boomdrivedev/sluice");
        assert!(matches!(sluice.status, Status::Unread { .. }));
        assert_eq!(sluice.held_back.is_none(), !disregard);
        assert_eq!(sluice.left_out_by_acknowledgements, left_out);
    }
}

#[test]
fn held_back_report_none_for_a_prerelease_not_asked_for() {
    let listed = || timbers("0.98.0-pre.1", &[], &[("0.98.0-pre.1", LOST)]);
    let sluice = run_of(&sluice_at("0.97.2"), listed(), None);
    assert_eq!(sluice.held_back, None);
    assert_eq!(sluice.prereleases_left_out, 1);
    let asked = run_of(&sluice_at("0.98.0-pre.0"), listed(), None);
    assert!(asked.held_back.unwrap().release.prerelease);
}

/// The newer releases of acme/cli, pinned at 1.2.3, of which 1.2.4 and
/// 1.3.0 are listed and `missing` are the files of 1.3.0 that the run found
/// not to be there; and the report as JSON.
fn cli_missing(
    missing: Option<Vec<MissingFile>>,
) -> (
    Vec<headwater_core::report::ReleaseReport>,
    serde_json::Value,
) {
    let cli = Identity::github("acme", "cli");
    let pinned = declared(
        "flake.lock#/nodes/cli",
        Pin::Known("1.2.3".into()),
        "cli",
        None,
    );
    let r = reading(vec![dependency("acme", "cli", vec![pinned])], "");
    let releases = ["1.2.4", "1.3.0"].map(|v| release(v, false, text("- a fix\n")));
    let answers = BTreeMap::from([(cli.clone(), listed(releases.to_vec()))]);
    let run = RunAccount {
        missing_files: missing
            .map(|files| ((cli, "1.3.0".to_string()), files))
            .into_iter()
            .collect(),
        ..RunAccount::default()
    };
    let report = derive(&r, &answers, &BTreeMap::new(), &run, &options(None));
    let newer = report.tiers[0].dependencies[0].newer.clone().unwrap();
    (newer, serde_json::to_value(&report).unwrap())
}

#[test]
fn missing_files_stand_on_the_release() {
    let file = MissingFile {
        address: "https://github.com/acme/cli/releases/download/v1.3.0/cli-aarch64-darwin.tar.gz"
            .into(),
        reason: "HTTP 404".into(),
    };
    let (newer, json) = cli_missing(Some(vec![file.clone()]));
    let given: Vec<(&str, &[MissingFile])> = newer
        .iter()
        .map(|r| (r.version.as_str(), r.missing_files.as_slice()))
        .collect();
    assert_eq!(given, [("1.3.0", &[file.clone()][..]), ("1.2.4", &[])]);
    assert_eq!(
        json["tiers"][0]["dependencies"][0]["newer"][0]["missing_files"],
        serde_json::json!([{"address": file.address, "reason": "HTTP 404"}])
    );
}

#[test]
fn missing_files_are_an_empty_list_where_none_was_asked_for() {
    let (newer, json) = cli_missing(None);
    assert_eq!(newer.len(), 2);
    assert_eq!(
        json["tiers"][0]["dependencies"][0]["newer"][0]["missing_files"],
        serde_json::json!([])
    );
}
