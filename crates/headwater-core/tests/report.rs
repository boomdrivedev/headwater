//! The derivation against fixed readings and fixed lookup answers. Each
//! case says, in its doc comment, what of a report it holds the core to.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use headwater_core::held::{tiers, Held, HeldAnswer, Scan, Scanned};
use headwater_core::report::{AdvisoriesStatus, AdvisoryAnswered, Answered, HeldReport, Status};
use headwater_core::seams::{Advisories, Advisory, Listed, Listing, NotesAnswer, Severity};
use headwater_core::{
    derive, Identity, Level, Options, Reading, Report, RepositoryState, RunAccount, TagScheme,
};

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
        headwater: "0.0.0".into(),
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

/// Each release's facts name the advisories, not withdrawn, naming its
/// dependency's pins; else `none` where they were read and none names them;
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
        &RunAccount::default(),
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
    held.record(&Scan {
        began: "2026-12-08T09:00:00Z".into(),
        identities: [(
            "pkg:npm/lodash".to_string(),
            Scanned {
                lookups: BTreeMap::new(),
                complete: true,
            },
        )]
        .into(),
    });
    let account = HeldReport {
        place: Some("/work/fixture/.git/headwater".into()),
        read: true,
        written: false,
        reason: Some("Permission denied (os error 13)".into()),
    };
    let run = RunAccount {
        tiers: tiers(&r, &held, "2026-12-08T10:00:00Z"),
        asked: BTreeSet::new(),
        held: account.clone(),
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
        serde_json::json!({"place": "/work/fixture/.git/headwater", "read": true, "written": false, "reason": "Permission denied (os error 13)"})
    );
}
