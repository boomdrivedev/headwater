//! The adapter's lines, held to the capture contract by the adapter
//! checks of the family's conformance pack, weir-pack, and each capture as
//! the adapter prints it: its key, source, event time, raw material, facts
//! and excerpt.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_boomdrive::run;
use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use headwater_core::drive::RepositoryReport;
use headwater_core::release_files::MissingFile;
use headwater_core::report::{AdvisoryAnswered, Answered};
use headwater_core::seams::{Advisories, Advisory, BreakingVersion, Listed, Listing, NotesAnswer};
use headwater_core::{derive, Identity, Options, Reading, RepositoryState, RunAccount, TagScheme};
use weir_capture::{read_declarations, read_line, Line};
use weir_pack::{check_lines, RawPlace};

mod support;

use support::{flake as app_flake, Repo, DAY_AGO, NOW};

fn reading() -> Reading {
    let declaration = Declaration {
        description: "nix-flake".into(),
        location: "flake.lock#/nodes/sluice".into(),
        says: "github:boomdrivedev/sluice/v0.97.2".into(),
        pin: Pin::Known("0.97.2".into()),
        label: Some("sluice".into()),
        tag_scheme: Some(TagScheme::default()),
        range: None,
        claims: vec!["flake.nix:42".into()],
        upstream: Some(Identity::github("boomdrivedev", "sluice")),
        registry: None,
        tool: None,
        revision: None,
    };
    Reading {
        state: RepositoryState {
            path: PathBuf::from("/work/boomdrive"),
            commit: Some("f954b77d".into()),
            changes: false,
        },
        deps: Deps {
            dependencies: vec![
                Dependency {
                    identity: Identity::github("boomdrivedev", "sluice"),
                    declarations: vec![declaration.clone()],
                },
                Dependency {
                    identity: Identity::github("boomdrivedev", "flume"),
                    declarations: vec![Declaration {
                        location: "flake.lock#/nodes/flume".into(),
                        label: Some("flume".into()),
                        ..declaration
                    }],
                },
            ],
            unread: vec![Unread {
                description: "nix-flake".into(),
                location: "flake.lock#/nodes/rex".into(),
                reason: "the input rex is of type tarball".into(),
                input: None,
            }],
        },
        config: Config::default(),
        descriptions: vec!["nix-flake".into()],
    }
}

fn release(version: &str, notes: NotesAnswer) -> Listed {
    Listed {
        tag: format!("v{version}"),
        version: version.into(),
        date: Some("2026-11-19T10:12:00Z".into()),
        link: format!("https://github.com/boomdrivedev/sluice/releases/tag/v{version}"),
        prerelease: Some(false),
        withdrawn: false,
        notes: Some(("github-release".into(), notes)),
        upstream_facts: BTreeMap::new(),
        breaking: vec![],
        breaking_unread: vec![],
    }
}

fn report() -> headwater_core::Report {
    let mut answers = BTreeMap::new();
    answers.insert(
        Identity::github("boomdrivedev", "sluice"),
        vec![Answered {
            lookup: "github-releases".into(),
            notes_lookup: Some("github-release".into()),
            asked_at: "2026-11-19T12:00:00Z".into(),
            held: None,
            listing: Listing::Listed(vec![
                release("0.97.2", NotesAnswer::Text("the pin's own".into())),
                release(
                    "0.97.5",
                    NotesAnswer::Text("## v0.97.5\r\n\r\n- a fix\r\n".into()),
                ),
                release("0.98.0", NotesAnswer::WroteNothing),
            ]),
        }],
    );
    answers.insert(
        Identity::github("boomdrivedev", "flume"),
        vec![Answered {
            lookup: "github-releases".into(),
            notes_lookup: Some("github-release".into()),
            asked_at: "2026-11-19T12:00:00Z".into(),
            held: None,
            listing: Listing::Unreached("HTTP 502".into()),
        }],
    );
    derive(
        &reading(),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &Options {
            notes_bytes: None,
            asked_at: "2026-11-19T12:00:00Z".into(),
            headwater: "9c1786a960ddfa50f30e8739c1130313336b0c18".into(),
            disregard_acknowledgements: false,
        },
    )
}

/// `report` as the report of `boomdrivedev/flume`, the one repository a
/// run reads.
fn flume(report: headwater_core::Report) -> Vec<RepositoryReport> {
    vec![RepositoryReport {
        repository: "boomdrivedev/flume".into(),
        report,
    }]
}

/// One capture per newer release, its raw files in the raw place, and
/// lines the pack's adapter checks pass.
#[test]
fn c12_one_capture_per_newer_release_passes_the_pack() {
    let raw = tempfile::tempdir().unwrap();
    let mut out = Vec::new();
    run(&flume(report())).print(raw.path(), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let breaches = check_lines(&lines, RawPlace::Folder(raw.path()), true);
    assert!(breaches.is_empty(), "the pack found breaches: {breaches:?}");

    let offers: Vec<_> = lines
        .iter()
        .filter_map(|l| match read_line(l).unwrap() {
            Line::Offer(offer) => Some(offer),
            _ => None,
        })
        .collect();
    let keys: Vec<&str> = offers.iter().map(|o| o.key.as_str()).collect();
    assert_eq!(
        keys,
        vec![
            "release/github/boomdrivedev/sluice/0.98.0",
            "release/github/boomdrivedev/sluice/0.97.5"
        ]
    );

    let fix = &offers[1];
    assert_eq!(fix.source, "release");
    assert_eq!(fix.event_at, "2026-11-19T10:12:00Z");
    assert_eq!(fix.title.as_deref(), Some("sluice 0.97.5"));
    assert_eq!(
        fix.url.as_deref(),
        Some("https://github.com/boomdrivedev/sluice/releases/tag/v0.97.5")
    );
    let excerpt = fix.excerpt.as_ref().unwrap();
    assert_eq!(excerpt.text, "## v0.97.5\r\n\r\n- a fix\r\n");
    assert_eq!(excerpt.kind.as_str(), "ask");
    assert_eq!(excerpt.asserted_by, "boomdrivedev/sluice");
    assert_eq!(
        excerpt.assertion,
        "sluice 0.97.5 is released; boomdrivedev/flume pins 0.97.2."
    );
    assert_eq!(
        excerpt.argues_with,
        vec![
            "boomdrivedev/flume/flake.lock#/nodes/sluice",
            "boomdrivedev/flume/flake.nix:42"
        ]
    );
    assert_eq!(fix.facts.to_json()["level"], "patch");
    assert_eq!(
        fix.facts.to_json()["identity"],
        "pkg:github/boomdrivedev/sluice"
    );
    let notes = std::fs::read(
        raw.path()
            .join("release/github/boomdrivedev/sluice/0.97.5/notes.md"),
    )
    .unwrap();
    assert_eq!(notes, b"## v0.97.5\r\n\r\n- a fix\r\n");

    // A release with no notes is offered with no excerpt: upstream wrote
    // nothing to assert.
    assert!(offers[0].excerpt.is_none());
    assert_eq!(offers[0].facts.to_json()["level"], "minor");

    let Line::Done(done) = read_line(lines.last().unwrap()).unwrap() else {
        panic!("the last line is no completion");
    };
    let failed: Vec<&str> = done.failed.iter().map(|f| f.what.as_str()).collect();
    assert_eq!(
        failed,
        vec!["flake.lock#/nodes/rex", "pkg:github/boomdrivedev/flume"]
    );
    assert_eq!(done.listed, 4);
}

/// The same report gives the same keys on every run.
#[test]
fn s6_the_same_release_keeps_its_key() {
    let one: Vec<String> = run(&flume(report()))
        .captures
        .iter()
        .map(|c| c.offer.key.as_str().to_string())
        .collect();
    let two: Vec<String> = run(&flume(report()))
        .captures
        .iter()
        .map(|c| c.offer.key.as_str().to_string())
        .collect();
    assert_eq!(one, two);
}

/// The adapter's declaration reads as the contract's.
#[test]
fn c1_the_declaration_reads() {
    let text =
        std::fs::read_to_string(format!("{}/adapter.toml", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let declared = read_declarations(&text).unwrap();
    assert_eq!(declared[0].name, "headwater");
    assert_eq!(declared[0].command, vec!["headwater", "capture"]);
    assert!(declared[0].secrets.is_empty());
}

fn options() -> Options {
    Options {
        notes_bytes: None,
        asked_at: "2026-11-19T12:00:00Z".into(),
        headwater: "9c1786a960ddfa50f30e8739c1130313336b0c18".into(),
        disregard_acknowledgements: false,
    }
}

/// A reading of one dependency, its declarations given.
fn reading_of(identity: Identity, declarations: Vec<Declaration>) -> Reading {
    Reading {
        deps: Deps {
            dependencies: vec![Dependency {
                identity,
                declarations,
            }],
            unread: vec![],
        },
        ..reading()
    }
}

fn listed(lookup: &str, releases: Vec<Listed>) -> Vec<Answered> {
    vec![Answered {
        lookup: lookup.into(),
        notes_lookup: None,
        asked_at: "2026-11-19T12:00:00Z".into(),
        held: None,
        listing: Listing::Listed(releases),
    }]
}

fn offers(report: &headwater_core::Report) -> Vec<weir_capture::Offer> {
    run(&flume(report.clone()))
        .captures
        .into_iter()
        .map(|c| c.offer)
        .collect()
}

/// A release of a dependency the watch list declares is keyed by its
/// label, as swancloud's release records are.
#[test]
fn s11_a_watch_list_entry_keeps_its_labels_key() {
    let declaration = Declaration {
        description: "watch-list".into(),
        location: ".config/headwater-watch.toml#/entry/mise".into(),
        says: "2026.10.10".into(),
        pin: Pin::Known("2026.10.10".into()),
        label: Some("mise".into()),
        tag_scheme: Some(TagScheme {
            prefix: "v".into(),
            calendar: true,
        }),
        range: None,
        claims: vec!["lib/release-sources.nix:42".into()],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    let mise = Identity::github("jdx", "mise");
    let mut answers = BTreeMap::new();
    answers.insert(
        mise.clone(),
        listed(
            "github-releases",
            vec![Listed {
                link: "https://github.com/jdx/mise/releases/tag/v2026.11.9".into(),
                ..release("2026.11.9", NotesAnswer::WroteNothing)
            }],
        ),
    );
    let report = derive(
        &reading_of(mise, vec![declaration]),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(),
    );
    let offered = offers(&report);
    let keys: Vec<String> = offered.iter().map(|o| o.key.as_str().to_string()).collect();
    assert_eq!(keys, vec!["release/mise/2026.11.9"]);
    assert_eq!(offered[0].title.as_deref(), Some("mise 2026.11.9"));
    assert_eq!(
        offered[0].url.as_deref(),
        Some("https://github.com/jdx/mise/releases/tag/v2026.11.9")
    );
}

/// The move its ecosystem spells travels in the offer's facts.
#[test]
fn sixty_six_the_move_travels_in_the_offer() {
    let declaration = Declaration {
        description: "npm".into(),
        location: "package.json#/dependencies/react".into(),
        says: "^18.2.0".into(),
        pin: Pin::Known("18.3.1".into()),
        label: Some("react".into()),
        tag_scheme: None,
        range: Some("^18.2.0".into()),
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    let react = Identity::parse("pkg:npm/react").unwrap();
    let mut answers = BTreeMap::new();
    answers.insert(
        react.clone(),
        listed(
            "npm",
            vec![Listed {
                prerelease: None,
                link: "https://www.npmjs.com/package/react/v/19.0.0".into(),
                ..release("19.0.0", NotesAnswer::WroteNothing)
            }],
        ),
    );
    let report = derive(
        &reading_of(react, vec![declaration]),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(),
    );
    let offers = offers(&report);
    assert_eq!(offers[0].key.as_str(), "release/npm/react/19.0.0");
    assert_eq!(
        offers[0].facts.to_json()["move"],
        "npm install react@19.0.0"
    );
}

/// A flake input pinned at a tag moves by an edit of its claims to the
/// release's tag and `nix flake lock`, and its capture carries that move.
#[test]
fn sixty_six_a_flake_input_carries_its_move() {
    let offers = offers(&report());
    let fix = offers
        .iter()
        .find(|o| o.key.as_str() == "release/github/boomdrivedev/sluice/0.97.5")
        .unwrap();
    assert_eq!(
        fix.facts.to_json()["move"],
        r"sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock"
    );
}

/// A reading of lodash pinned at 4.17.20 and time at 0.3.47, as npm's and
/// Cargo's descriptions would read them.
fn packages_reading() -> Reading {
    let declared = |location: &str, pin: &str, label: &str| Declaration {
        description: "fixture".into(),
        location: location.into(),
        says: pin.into(),
        pin: Pin::Known(pin.into()),
        label: Some(label.into()),
        tag_scheme: Some(TagScheme::default()),
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    Reading {
        deps: Deps {
            dependencies: vec![
                Dependency {
                    identity: Identity::parse("pkg:npm/lodash").unwrap(),
                    declarations: vec![declared(
                        "package-lock.json#/packages/node_modules~1lodash",
                        "4.17.20",
                        "lodash",
                    )],
                },
                Dependency {
                    identity: Identity::parse("pkg:cargo/time").unwrap(),
                    declarations: vec![declared("Cargo.lock#/package/time", "0.3.47", "time")],
                },
            ],
            unread: vec![],
        },
        descriptions: vec!["fixture".into()],
        ..reading()
    }
}

fn listed_at(identity: &str, version: &str) -> (Identity, Vec<Answered>) {
    (
        Identity::parse(identity).unwrap(),
        vec![Answered {
            lookup: "fixture".into(),
            notes_lookup: Some("fixture".into()),
            asked_at: "2026-11-19T12:00:00Z".into(),
            held: None,
            listing: Listing::Listed(vec![Listed {
                tag: format!("v{version}"),
                version: version.into(),
                date: Some("2026-11-19T10:12:00Z".into()),
                link: format!("https://example.invalid/{version}"),
                prerelease: Some(false),
                withdrawn: false,
                notes: Some(("fixture".into(), NotesAnswer::Text("a fix\n".into()))),
                upstream_facts: BTreeMap::new(),
                breaking: vec![],
                breaking_unread: vec![],
            }]),
        }],
    )
}

/// Each capture's facts carry the advisories as the report gives them, a
/// list of the advisories' identities or `none`, never a list of no
/// values, which weir refuses, and the pack finds no breach.
#[test]
fn seventy_one_a_captures_facts_name_its_advisories() {
    let answers: BTreeMap<Identity, Vec<Answered>> = [
        listed_at("pkg:npm/lodash", "4.17.21"),
        listed_at("pkg:cargo/time", "0.3.48"),
    ]
    .into_iter()
    .collect();
    let mut advisories = BTreeMap::new();
    advisories.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![AdvisoryAnswered {
            lookup: "osv".into(),
            version: "4.17.20".into(),
            answer: Advisories::Read(vec![Advisory {
                id: "GHSA-35jh-r3h4-6jhm".into(),
                aliases: vec!["CVE-2021-23337".into()],
                summary: Some("Command Injection in lodash".into()),
                severity: vec![],
                database_severity: Some("HIGH".into()),
                withdrawn: None,
                link: "https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm".into(),
            }]),
        }],
    );
    advisories.insert(
        Identity::parse("pkg:cargo/time").unwrap(),
        vec![AdvisoryAnswered {
            lookup: "osv".into(),
            version: "0.3.47".into(),
            answer: Advisories::Read(vec![]),
        }],
    );
    let report = derive(
        &packages_reading(),
        &answers,
        &advisories,
        &RunAccount {
            release_advisories: BTreeMap::from([(
                Identity::parse("pkg:npm/lodash").unwrap(),
                vec![AdvisoryAnswered {
                    lookup: "osv".into(),
                    version: "4.17.21".into(),
                    answer: Advisories::Read(vec![]),
                }],
            )]),
            ..RunAccount::default()
        },
        &options(),
    );
    let raw = tempfile::tempdir().unwrap();
    let mut out = Vec::new();
    run(&flume(report)).print(raw.path(), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let breaches = check_lines(&lines, RawPlace::Folder(raw.path()), true);
    assert!(breaches.is_empty(), "the pack found breaches: {breaches:?}");

    // The values of each offer's `advisories` fact, as the line read back
    // gives them: weir spells a fact of one value as the value.
    let facts: BTreeMap<String, Vec<serde_json::Value>> = lines
        .iter()
        .filter_map(|l| match read_line(l).unwrap() {
            Line::Offer(offer) => Some((
                offer.key.as_str().to_string(),
                offer
                    .facts
                    .get("advisories")
                    .expect("every capture states its advisories")
                    .iter()
                    .map(|v| v.to_json())
                    .collect(),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        facts["release/npm/lodash/4.17.21"],
        vec![serde_json::json!("GHSA-35jh-r3h4-6jhm")]
    );
    assert_eq!(
        facts["release/cargo/time/0.3.48"],
        vec![serde_json::json!("none")]
    );
}

/// OSV unreached for lodash fails it in the completion naming `osv: HTTP
/// 503`, while its newer release is still captured, its advisories
/// `unread`, and the pack finds no breach.
#[test]
fn eighteen_an_unreached_advisory_lookup_fails_its_dependency_and_keeps_its_captures() {
    let answers: BTreeMap<Identity, Vec<Answered>> = [listed_at("pkg:npm/lodash", "4.17.21")]
        .into_iter()
        .collect();
    let mut advisories = BTreeMap::new();
    advisories.insert(
        Identity::parse("pkg:npm/lodash").unwrap(),
        vec![AdvisoryAnswered {
            lookup: "osv".into(),
            version: "4.17.20".into(),
            answer: Advisories::Unreached("HTTP 503".into()),
        }],
    );
    let reading = Reading {
        deps: Deps {
            dependencies: packages_reading().deps.dependencies[..1].to_vec(),
            unread: vec![],
        },
        ..packages_reading()
    };
    let report = derive(
        &reading,
        &answers,
        &advisories,
        &RunAccount::default(),
        &options(),
    );
    let raw = tempfile::tempdir().unwrap();
    let mut out = Vec::new();
    run(&flume(report)).print(raw.path(), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let breaches = check_lines(&lines, RawPlace::Folder(raw.path()), true);
    assert!(breaches.is_empty(), "the pack found breaches: {breaches:?}");

    let Line::Offer(offer) = read_line(lines[0]).unwrap() else {
        panic!("the first line is no offer");
    };
    assert_eq!(offer.key.as_str(), "release/npm/lodash/4.17.21");
    assert_eq!(offer.facts.to_json()["advisories"], "unread");

    let Line::Done(done) = read_line(lines.last().unwrap()).unwrap() else {
        panic!("the last line is no completion");
    };
    let failed: Vec<(&str, &str)> = done
        .failed
        .iter()
        .map(|f| (f.what.as_str(), f.why.as_str()))
        .collect();
    assert_eq!(
        failed,
        vec![("pkg:npm/lodash", "boomdrivedev/flume: osv: HTTP 503")]
    );
    assert_eq!(done.listed, 2);
}

/// The step that sluice 0.97.5's notes name.
const MOVE_QUEUE: &str = "Move queue.toml to sluice.toml on each host.";

/// Notes as the family prints them, naming `step` under `Moving a host`.
fn notes_naming(step: &str) -> NotesAnswer {
    NotesAnswer::Text(format!(
        "### Features\n\n- Land a bolt on green.\n\n### Moving a host\n\n- {step}\n\n### Tools\n\n- sluice\n"
    ))
}

/// Notes as the family prints them where a host takes no step by hand.
fn naming_no_step() -> NotesAnswer {
    NotesAnswer::Text(
        "### Moving a host\n\nA host takes no step by hand to move to this release.\n".into(),
    )
}

/// The report of a flake that pins sluice at 0.97.2, from GitHub's listing
/// of `releases`.
fn sluice_report(releases: Vec<Listed>) -> headwater_core::Report {
    let sluice = reading().deps.dependencies[0].clone();
    let mut answers = BTreeMap::new();
    answers.insert(
        sluice.identity.clone(),
        vec![Answered {
            lookup: "github-releases".into(),
            notes_lookup: Some("github-release".into()),
            listing: Listing::Listed(releases),
            asked_at: "2026-11-19T12:00:00Z".into(),
            held: None,
        }],
    );
    derive(
        &reading_of(sluice.identity, sluice.declarations),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(),
    )
}

/// The run's lines, its raw files written under `raw`, after the pack
/// finds no breach of them.
fn printed(report: &headwater_core::Report, raw: &std::path::Path) -> Vec<String> {
    let mut out = Vec::new();
    run(&flume(report.clone())).print(raw, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let breaches = check_lines(&lines, RawPlace::Folder(raw), true);
    assert!(breaches.is_empty(), "the pack found breaches: {breaches:?}");
    lines.into_iter().map(str::to_string).collect()
}

/// The values of each offer's `host-steps` fact, by key, as the lines read
/// back give them: weir spells a fact of one value as the value.
fn host_steps(lines: &[String]) -> BTreeMap<String, Vec<serde_json::Value>> {
    lines
        .iter()
        .filter_map(|l| match read_line(l).unwrap() {
            Line::Offer(offer) => Some((
                offer.key.as_str().to_string(),
                offer
                    .facts
                    .get("host-steps")
                    .expect("every capture states its steps by hand")
                    .iter()
                    .map(|v| v.to_json())
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

/// A step that 0.97.5's notes name travels in its offer and in 0.98.0's,
/// whose own notes name none, and the pack finds no breach.
#[test]
fn host_steps_a_step_named_before_the_release_travels_in_both_offers() {
    let report = sluice_report(vec![
        release("0.97.5", notes_naming(MOVE_QUEUE)),
        release("0.98.0", naming_no_step()),
    ]);
    let raw = tempfile::tempdir().unwrap();
    let steps = host_steps(&printed(&report, raw.path()));
    let step = vec![serde_json::json!(MOVE_QUEUE)];
    assert_eq!(steps["release/github/boomdrivedev/sluice/0.97.5"], step);
    assert_eq!(steps["release/github/boomdrivedev/sluice/0.98.0"], step);
}

/// Where no release since the pin names a step, each offer gives `none`,
/// never a list of no values, and the pack finds no breach.
#[test]
fn host_steps_none_where_no_release_since_the_pin_names_one() {
    let report = sluice_report(vec![
        release("0.97.5", naming_no_step()),
        release(
            "0.98.0",
            NotesAnswer::Text("### Tools\n\n- sluice\n".into()),
        ),
    ]);
    let raw = tempfile::tempdir().unwrap();
    let steps = host_steps(&printed(&report, raw.path()));
    let none = vec![serde_json::json!("none")];
    assert_eq!(steps["release/github/boomdrivedev/sluice/0.97.5"], none);
    assert_eq!(steps["release/github/boomdrivedev/sluice/0.98.0"], none);
}

/// Notes unread in the span make the fact `unread`, though a later release
/// names a step, and the raw `release.json` gives the step and the unread
/// notes whole.
#[test]
fn host_steps_unread_beside_a_step() {
    let report = sluice_report(vec![
        release("0.97.5", NotesAnswer::Unread("HTTP 502".into())),
        release("0.98.0", notes_naming(MOVE_QUEUE)),
    ]);
    let raw = tempfile::tempdir().unwrap();
    let steps = host_steps(&printed(&report, raw.path()));
    assert_eq!(
        steps["release/github/boomdrivedev/sluice/0.98.0"],
        vec![serde_json::json!("unread")]
    );
    let answered: serde_json::Value = serde_json::from_slice(
        &std::fs::read(
            raw.path()
                .join("release/github/boomdrivedev/sluice/0.98.0/release.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        answered["host_steps"],
        serde_json::json!({
            "releases": ["0.97.5", "0.98.0"],
            "named": [{"version": "0.98.0", "lookup": "github-release", "step": MOVE_QUEUE}],
            "unread": [{"version": "0.97.5", "lookup": "github-release", "reason": "HTTP 502"}]
        })
    );
}

/// A release no notes lookup reads names no step: its offer gives `none`.
#[test]
fn host_steps_none_for_a_release_no_notes_lookup_reads() {
    let declaration = Declaration {
        description: "npm".into(),
        location: "package.json#/dependencies/react".into(),
        says: "^18.2.0".into(),
        pin: Pin::Known("18.3.1".into()),
        label: Some("react".into()),
        tag_scheme: None,
        range: Some("^18.2.0".into()),
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    let react = Identity::parse("pkg:npm/react").unwrap();
    let mut answers = BTreeMap::new();
    answers.insert(
        react.clone(),
        listed(
            "npm",
            vec![Listed {
                prerelease: None,
                link: "https://www.npmjs.com/package/react/v/19.0.0".into(),
                notes: None,
                ..release("19.0.0", NotesAnswer::WroteNothing)
            }],
        ),
    );
    let report = derive(
        &reading_of(react, vec![declaration]),
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(),
    );
    let raw = tempfile::tempdir().unwrap();
    let steps = host_steps(&printed(&report, raw.path()));
    assert_eq!(
        steps["release/npm/react/19.0.0"],
        vec![serde_json::json!("none")]
    );
}

/// The schema sets on `stable`, named in `devenv.yaml:15` at a revision,
/// are offered `stable`'s head: the capture of the head names the release
/// at its commit and carries the move of the revision to it, an edit of
/// the claim and `devenv update schemas`.
#[test]
fn branch_pin_capture_of_the_head_carries_the_move_to_it() {
    const AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
    const HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";
    let schemas = Identity::github("boomdrivedev", "schemas");
    let declaration = Declaration {
        description: "devenv".into(),
        location: "devenv.lock#/nodes/schemas".into(),
        says: format!("github:boomdrivedev/schemas/{AT}"),
        pin: Pin::Unknown(format!("the input names the revision {AT}, not a tag")),
        label: Some("schemas".into()),
        tag_scheme: None,
        range: None,
        claims: vec!["devenv.yaml:15".into()],
        upstream: Some(schemas.clone()),
        registry: None,
        tool: None,
        revision: Some(AT.into()),
    };
    let reading = Reading {
        config: Config::parse(
            "[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n",
        )
        .unwrap(),
        descriptions: vec!["devenv".into()],
        ..reading_of(schemas.clone(), vec![declaration])
    };
    let mut answers = BTreeMap::new();
    answers.insert(
        schemas,
        vec![Answered {
            lookup: "branch".into(),
            notes_lookup: Some("branch".into()),
            asked_at: "2026-12-11T19:00:00Z".into(),
            held: None,
            listing: Listing::Listed(vec![Listed {
                tag: HEAD.into(),
                version: HEAD.into(),
                date: Some("2026-12-11T18:04:00Z".into()),
                link: format!("https://github.com/boomdrivedev/schemas/commit/{HEAD}"),
                prerelease: Some(false),
                withdrawn: false,
                notes: Some((
                    "branch".into(),
                    NotesAnswer::Text("control-plane-v1.9.0 (archive sha256:dba0c4f8)".into()),
                )),
                upstream_facts: BTreeMap::new(),
                breaking: vec![],
                breaking_unread: vec![],
            }]),
        }],
    );
    let report = derive(
        &reading,
        &answers,
        &BTreeMap::new(),
        &RunAccount::default(),
        &options(),
    );
    let head = &report.tiers[0].dependencies[0].newer.as_ref().unwrap()[0];
    assert_eq!(
        head.release,
        format!("pkg:github/boomdrivedev/schemas@{HEAD}")
    );
    let offers = offers(&report);
    assert_eq!(offers.len(), 1);
    assert_eq!(
        offers[0].key.as_str(),
        format!("release/github/boomdrivedev/schemas/{HEAD}")
    );
    assert_eq!(
        offers[0].facts.to_json()["move"],
        r"sed -i.orig -E -e '15s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas"
    );
}

/// A reading of a flake that pins sluice at `pin`, claimed at
/// `flake.nix:<line>`, under the tiers declaration `config`.
fn sluice_at(pin: &str, line: u32, config: &str) -> Reading {
    let sluice = reading().deps.dependencies[0].clone();
    let declaration = Declaration {
        says: format!("github:boomdrivedev/sluice/v{pin}"),
        pin: Pin::Known(pin.into()),
        claims: vec![format!("flake.nix:{line}")],
        ..sluice.declarations[0].clone()
    };
    Reading {
        config: Config::parse(config).unwrap(),
        ..reading_of(sluice.identity, vec![declaration])
    }
}

/// The reports of each repository of `drive`, each reading's tool listed
/// by GitHub as `releases`.
fn drive_of(drive: Vec<(&str, Reading)>, releases: &[Listed]) -> Vec<RepositoryReport> {
    let by_github = |(repository, reading)| (repository, reading, "github-releases");
    drive_by(drive.into_iter().map(by_github).collect(), releases)
}

/// The reports of each repository of `drive`, each reading's tool listed
/// by the lookup named beside it as `releases`.
fn drive_by(drive: Vec<(&str, Reading, &str)>, releases: &[Listed]) -> Vec<RepositoryReport> {
    drive
        .into_iter()
        .map(|(repository, reading, lookup)| {
            let answers = BTreeMap::from([(
                reading.deps.dependencies[0].identity.clone(),
                vec![Answered {
                    lookup: lookup.into(),
                    notes_lookup: Some("github-release".into()),
                    listing: Listing::Listed(releases.to_vec()),
                    asked_at: "2026-11-19T12:00:00Z".into(),
                    held: None,
                }],
            )]);
            RepositoryReport {
                repository: repository.into(),
                report: derive(
                    &reading,
                    &answers,
                    &BTreeMap::new(),
                    &RunAccount::default(),
                    &options(),
                ),
            }
        })
        .collect()
}

/// The run's lines for the reports of a drive, its raw files written under
/// `raw`, after the pack finds no breach of them.
fn drive_lines(reports: &[RepositoryReport], raw: &std::path::Path) -> Vec<Line> {
    let mut out = Vec::new();
    run(reports).print(raw, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let breaches = check_lines(&lines, RawPlace::Folder(raw), true);
    assert!(breaches.is_empty(), "the pack found breaches: {breaches:?}");
    lines.iter().map(|l| read_line(l).unwrap()).collect()
}

fn drive_offers(lines: &[Line]) -> Vec<&weir_capture::Offer> {
    lines
        .iter()
        .filter_map(|l| match l {
            Line::Offer(offer) => Some(offer),
            _ => None,
        })
        .collect()
}

/// Two repositories offer one release: `boomdrivedev/flume` and
/// `boomdrivedev/crew` each pin sluice at 0.97.2, and 0.97.5 is newer. The
/// run offers one capture, offered to both in the order read.
#[test]
fn takes_capture_two_repositories_offer_one_release() {
    let reports = drive_of(
        vec![
            ("boomdrivedev/flume", sluice_at("0.97.2", 42, "")),
            ("boomdrivedev/crew", sluice_at("0.97.2", 30, "")),
        ],
        &[release("0.97.5", NotesAnswer::Text("- a fix\n".into()))],
    );
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    let offers = drive_offers(&lines);
    assert_eq!(offers.len(), 1);
    assert_eq!(
        offers[0].key.as_str(),
        "release/github/boomdrivedev/sluice/0.97.5"
    );
    assert_eq!(
        offers[0].facts.to_json()["offered_to"],
        serde_json::json!(["boomdrivedev/flume", "boomdrivedev/crew"])
    );
}

/// The binding that holds sluice to timber's `stable`.
const ON_STABLE: &str =
    "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/sluice\"]\nchannel = \"stable\"\n";

/// `acme/infra` pins sluice at 0.97.0 on no channel and `acme/web-app` at
/// 0.97.2 on timber's `stable`, and GitHub and `stable` each list 0.97.5:
/// the one capture states the pin 0.97.0 and both lookups, and the pack
/// finds no breach.
#[test]
fn timber_at_once_capture_states_both_lookups() {
    let reports = drive_by(
        vec![
            ("acme/infra", sluice_at("0.97.0", 42, ""), "github-releases"),
            ("acme/web-app", sluice_at("0.97.2", 30, ON_STABLE), "timber"),
        ],
        &[release("0.97.5", NotesAnswer::Text("- a fix\n".into()))],
    );
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    let offers = drive_offers(&lines);
    assert_eq!(offers.len(), 1);
    let facts = offers[0].facts.to_json();
    assert_eq!(facts["pin"], "0.97.0");
    assert_eq!(
        facts["lookup"],
        serde_json::json!(["github-releases", "timber"])
    );
}

/// `acme/web-app` pins sluice at 0.88.0 on `stable`, ten versions behind
/// its head, 0.97.5, which is all that timber lists: the run offers one
/// capture, of the head, whose `lookup` is `timber`.
#[test]
fn timber_at_once_capture_offers_the_head_alone_ten_versions_behind() {
    let reports = drive_by(
        vec![("acme/web-app", sluice_at("0.88.0", 42, ON_STABLE), "timber")],
        &[release("0.97.5", NotesAnswer::Text("- a fix\n".into()))],
    );
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    let offers = drive_offers(&lines);
    let keys: Vec<&str> = offers.iter().map(|o| o.key.as_str()).collect();
    assert_eq!(keys, vec!["release/github/boomdrivedev/sluice/0.97.5"]);
    assert_eq!(offers[0].facts.to_json()["lookup"], "timber");
}

/// No repository takes the release: the one repository read ignores
/// sluice. The run still offers its capture, with no fact `offered_to`,
/// and the pack finds no breach.
#[test]
fn takes_capture_no_repository_takes_it_carries_no_offered_to() {
    let reports = drive_of(
        vec![(
            "boomdrivedev/flume",
            sluice_at(
                "0.97.2",
                42,
                "[updates]\nignore = [\"pkg:github/boomdrivedev/sluice\"]\n",
            ),
        )],
        &[release("0.97.5", NotesAnswer::Text("- a fix\n".into()))],
    );
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    let offers = drive_offers(&lines);
    assert_eq!(offers.len(), 1);
    assert_eq!(
        offers[0].key.as_str(),
        "release/github/boomdrivedev/sluice/0.97.5"
    );
    assert!(offers[0].facts.get("offered_to").is_none());
}

/// Two repositories in the excerpt: `boomdrivedev/flume` pins sluice at
/// 0.97.2 at `flake.nix:42`, and `boomdrivedev/crew` at 0.97.4 at
/// `flake.nix:30`, both taking 0.97.5.
#[test]
fn takes_capture_two_repositories_in_the_excerpt() {
    let reports = drive_of(
        vec![
            ("boomdrivedev/flume", sluice_at("0.97.2", 42, "")),
            ("boomdrivedev/crew", sluice_at("0.97.4", 30, "")),
        ],
        &[release(
            "0.97.5",
            NotesAnswer::Text("## v0.97.5\r\n\r\n- a fix\r\n".into()),
        )],
    );
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    let offers = drive_offers(&lines);
    let excerpt = offers[0].excerpt.as_ref().unwrap();
    assert_eq!(
        excerpt.assertion,
        "sluice 0.97.5 is released; boomdrivedev/flume pins 0.97.2, boomdrivedev/crew pins 0.97.4."
    );
    assert_eq!(
        excerpt.argues_with,
        vec![
            "boomdrivedev/flume/flake.lock#/nodes/sluice",
            "boomdrivedev/flume/flake.nix:42",
            "boomdrivedev/crew/flake.lock#/nodes/sluice",
            "boomdrivedev/crew/flake.nix:30",
        ]
    );
    assert_eq!(offers[0].facts.to_json()["pin"], "0.97.2");
}

/// The raw material names each repository: `acme/web-app` pins tokio at
/// 1.40.0 and ignores it, `acme/infra` pins it at 1.43.0 and takes it, and
/// 1.43.1 is newer.
#[test]
fn takes_capture_repositories_json_names_each_repository() {
    let tokio = Identity::parse("pkg:cargo/tokio").unwrap();
    let at = |pin: &str, config: &str| Reading {
        config: Config::parse(config).unwrap(),
        ..reading_of(
            tokio.clone(),
            vec![Declaration {
                description: "cargo".into(),
                location: "Cargo.lock#/package/tokio".into(),
                says: pin.into(),
                pin: Pin::Known(pin.into()),
                label: Some("tokio".into()),
                tag_scheme: None,
                range: None,
                claims: vec![],
                upstream: None,
                registry: None,
                tool: None,
                revision: None,
            }],
        )
    };
    let reports: Vec<RepositoryReport> = [
        (
            "acme/web-app",
            at("1.40.0", "[updates]\nignore = [\"pkg:cargo/tokio\"]\n"),
        ),
        ("acme/infra", at("1.43.0", "")),
    ]
    .into_iter()
    .map(|(repository, reading)| {
        let answers = BTreeMap::from([listed_at("pkg:cargo/tokio", "1.43.1")]);
        RepositoryReport {
            repository: repository.into(),
            report: derive(
                &reading,
                &answers,
                &BTreeMap::new(),
                &RunAccount::default(),
                &options(),
            ),
        }
    })
    .collect();
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    let offers = drive_offers(&lines);
    assert_eq!(offers[0].key.as_str(), "release/cargo/tokio/1.43.1");
    assert!(offers[0]
        .raw
        .contains(&"release/cargo/tokio/1.43.1/repositories.json".to_string()));
    let repositories: serde_json::Value = serde_json::from_slice(
        &std::fs::read(
            raw.path()
                .join("release/cargo/tokio/1.43.1/repositories.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let given: Vec<(&str, bool, &str, &str)> = repositories
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["repository"].as_str().unwrap(),
                r["offered"].as_bool().unwrap(),
                r["pin"].as_str().unwrap(),
                r["level"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        given,
        vec![
            ("acme/web-app", false, "1.40.0", "minor"),
            ("acme/infra", true, "1.43.0", "patch"),
        ]
    );
    assert_eq!(
        repositories[1]["places"],
        serde_json::json!(["Cargo.lock#/package/tokio"])
    );
    assert_eq!(repositories[1]["host_steps"], "none");
    assert_eq!(offers[0].facts.to_json()["pin"], "1.43.0");
    assert_eq!(offers[0].facts.to_json()["offered_to"], "acme/infra");
}

/// Steps by hand since the oldest pin: `boomdrivedev/flume` pins sluice at
/// 0.97.2, `boomdrivedev/crew` at 0.97.5, both take it, 0.97.5's notes name
/// a step and 0.98.0's none. The capture of 0.98.0 carries the step.
#[test]
fn takes_capture_steps_since_the_oldest_pin() {
    let reports = drive_of(
        vec![
            ("boomdrivedev/crew", sluice_at("0.97.5", 30, "")),
            ("boomdrivedev/flume", sluice_at("0.97.2", 42, "")),
        ],
        &[
            release("0.97.5", notes_naming(MOVE_QUEUE)),
            release("0.98.0", naming_no_step()),
        ],
    );
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    let offers = drive_offers(&lines);
    let newest = offers
        .iter()
        .find(|o| o.key.as_str() == "release/github/boomdrivedev/sluice/0.98.0")
        .unwrap();
    assert_eq!(newest.facts.to_json()["host-steps"], MOVE_QUEUE);
    assert_eq!(newest.facts.to_json()["pin"], "0.97.2");
    assert_eq!(
        newest.facts.to_json()["offered_to"],
        serde_json::json!(["boomdrivedev/crew", "boomdrivedev/flume"])
    );
}

/// A failure names its repository: `boomdrivedev/crew`'s report holds
/// flume unread, GitHub's lookup answering `HTTP 502`.
#[test]
fn takes_capture_a_failure_names_its_repository() {
    let reports = vec![RepositoryReport {
        repository: "boomdrivedev/crew".into(),
        report: report(),
    }];
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    let Some(Line::Done(done)) = lines.last() else {
        panic!("the last line is no completion");
    };
    let failed: Vec<(&str, &str)> = done
        .failed
        .iter()
        .map(|f| (f.what.as_str(), f.why.as_str()))
        .collect();
    assert_eq!(
        failed,
        vec![
            (
                "flake.lock#/nodes/rex",
                "boomdrivedev/crew: the input rex is of type tarball"
            ),
            (
                "pkg:github/boomdrivedev/flume",
                "boomdrivedev/crew: github-releases: HTTP 502"
            ),
        ]
    );
}

/// `release` of sluice, with notes, where timber says that each of
/// `versions` holds a breaking change, with its notes.
fn broken(release_at: &str, versions: &[(&str, NotesAnswer)]) -> Listed {
    Listed {
        breaking: versions
            .iter()
            .map(|(version, notes)| BreakingVersion {
                version: version.to_string(),
                notes: Some(notes.clone()),
            })
            .collect(),
        ..release(release_at, NotesAnswer::Text("- a fix\n".into()))
    }
}

/// Notes whose section of breaking changes holds `lines`.
fn broke(lines: &[&str]) -> NotesAnswer {
    NotesAnswer::Text(format!("### Breaking changes\n- {}\n", lines.join("\n- ")))
}

const RENAMED: &str = "**queue**: Rename queue.toml to sluice.toml";

/// The one offer of a run over `drive`, each repository pinning sluice on
/// timber's `stable`, which lists `listed`; and its `repositories.json`.
fn offer_of(drive: &[(&str, &str)], listed: Listed) -> (weir_capture::Offer, serde_json::Value) {
    let drive = drive
        .iter()
        .map(|(repository, pin)| (*repository, sluice_at(pin, 42, ON_STABLE), "timber"))
        .collect();
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&drive_by(drive, &[listed]), raw.path());
    let offers = drive_offers(&lines);
    assert_eq!(offers.len(), 1);
    let file = raw
        .path()
        .join(format!("{}/repositories.json", offers[0].key.as_str()));
    let repositories = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    (offers[0].clone(), repositories)
}

/// The fact `breaking-changes` of 0.98.0's capture for a pin at 0.97.2, a
/// lone value as a list of one.
fn breaking_fact(versions: &[(&str, NotesAnswer)]) -> Option<Vec<String>> {
    let (offer, _) = offer_of(&[("acme/web-app", "0.97.2")], broken("0.98.0", versions));
    let facts = offer.facts.to_json();
    let level = if versions.is_empty() {
        "minor"
    } else {
        "major"
    };
    assert_eq!(facts["level"], level);
    facts.get("breaking-changes").map(|fact| match fact {
        serde_json::Value::String(one) => vec![one.clone()],
        list => serde_json::from_value(list.clone()).unwrap(),
    })
}

#[test]
fn breaking_capture_carries_a_line_from_a_version_between() {
    let fact = breaking_fact(&[("0.97.5", broke(&[RENAMED]))]);
    assert_eq!(fact, Some(vec![RENAMED.to_string()]));
}

#[test]
fn breaking_capture_says_where_the_notes_name_none() {
    let fact = breaking_fact(&[("0.98.0", NotesAnswer::WroteNothing)]);
    let said = "0.98.0 breaks something, and its notes do not say what.";
    assert_eq!(fact, Some(vec![said.to_string()]));
}

#[test]
fn breaking_capture_says_where_the_notes_are_unread() {
    let fact = breaking_fact(&[("0.97.5", NotesAnswer::Unread("no history".into()))]);
    let said = "0.97.5 breaks something, and its notes could not be read: no history.";
    assert_eq!(fact, Some(vec![said.to_string()]));
}

#[test]
fn breaking_capture_with_none_carries_no_fact() {
    assert_eq!(breaking_fact(&[]), None);
}

/// Each line once, though two versions have it, oldest version first.
#[test]
fn breaking_capture_says_it_in_the_excerpt() {
    let versions = [
        ("0.98.0", broke(&["Drop --all", RENAMED])),
        ("0.97.5", broke(&[RENAMED])),
    ];
    let (offer, _) = offer_of(&[("acme/web-app", "0.97.2")], broken("0.98.0", &versions));
    assert_eq!(
        offer.excerpt.unwrap().assertion,
        format!("sluice 0.98.0 is released; acme/web-app pins 0.97.2. It breaks something: {RENAMED}; Drop --all")
    );
}

#[test]
fn breaking_capture_gives_each_repository_its_own() {
    let drive = [("acme/web-app", "0.97.2"), ("acme/infra", "0.97.5")];
    let listed = broken("0.97.6", &[("0.97.5", broke(&[RENAMED]))]);
    let (_, repositories) = offer_of(&drive, listed);
    assert_eq!(repositories[0]["level"], "major");
    assert_eq!(repositories[0]["breaking_changes"][0]["version"], "0.97.5");
    assert_eq!(
        repositories[0]["breaking_changes"][0]["lines"],
        serde_json::json!([RENAMED])
    );
    assert_eq!(repositories[1]["level"], "patch");
    assert_eq!(repositories[1]["breaking_changes"], serde_json::json!([]));
}

/// Read as TOML, since the weir at headwater's pin does not read the field.
#[test]
fn trigger_the_declaration_names_timbers() {
    let text =
        std::fs::read_to_string(format!("{}/adapter.toml", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let declared: toml::Table = toml::from_str(&text).unwrap();
    assert_eq!(
        declared["adapter"]["headwater"]["trigger"].as_str(),
        Some("timber")
    );
}

const APP_KEY: &str = "release/github/acme/app/0.98.0";

/// `acme/web-app`, whose app at 0.97.2 is held back from 0.98.0 since
/// `first_unread_at`.
fn web_app(first_unread_at: &'static str) -> Repo {
    Repo::new("acme/web-app", vec![app_flake("0.97.2")], first_unread_at)
}

/// The offers of a run over `repos`, which the pack finds no breach of.
fn offers_over(repos: Vec<Repo>) -> Vec<weir_capture::Offer> {
    let reports: Vec<RepositoryReport> = repos.into_iter().map(Repo::report).collect();
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&reports, raw.path());
    drive_offers(&lines).into_iter().cloned().collect()
}

/// A day has passed: one offer, under the ordinary key and `held-back`, its
/// raw files under it, at level undecided, in headwater's own words, and no
/// fact that marks it.
#[test]
fn held_back_capture_passes_the_pack() {
    let given = offers_over(vec![web_app(DAY_AGO)]);
    let [offer] = given.as_slice() else {
        panic!("{given:?}")
    };
    let key = format!("{APP_KEY}/held-back");
    assert_eq!(offer.key.as_str(), key);
    let files = ["notes.md", "release.json", "repositories.json"];
    assert_eq!(offer.raw, files.map(|file| format!("{key}/{file}")));
    let facts = offer.facts.to_json();
    assert_eq!(facts["level"], "undecided");
    assert_eq!(facts["pin"], "0.97.2");
    assert_eq!(facts["offered_to"], "acme/web-app");
    assert!(!facts.to_string().contains("held"), "{facts}");
    let excerpt = offer.excerpt.as_ref().unwrap();
    assert_eq!(excerpt.asserted_by, "headwater");
    assert_eq!(excerpt.position, "scan");
    assert_eq!(excerpt.kind, weir_capture::Nature::Ask);
    assert_eq!(
        excerpt.assertion,
        "app 0.98.0 is released and held back; acme/web-app pins 0.97.2."
    );
    assert_eq!(offers_over(vec![web_app(NOW)]), vec![]);
}

/// Two runs, two hosts, or two repositories in either order: one key.
#[test]
fn held_back_capture_keeps_one_key_over_runs_and_repositories() {
    let infra = || Repo::new("acme/infra", vec![app_flake("0.97.4")], DAY_AGO);
    for repos in [
        vec![web_app(DAY_AGO)],
        vec![web_app("2026-12-01T09:00:00Z")],
        vec![web_app(DAY_AGO), infra()],
        vec![infra(), web_app(NOW)],
    ] {
        let given = offers_over(repos);
        let keys: Vec<&str> = given.iter().map(|o| o.key.as_str()).collect();
        assert_eq!(keys, [format!("{APP_KEY}/held-back")]);
    }
}

/// The version is read: the ordinary offer comes, under its own key, as
/// what the versions then say, and nothing is held back.
#[test]
fn held_back_capture_leaves_the_ordinary_key_free() {
    let mut read = web_app(DAY_AGO);
    read.unread = vec![];
    let given = offers_over(vec![read]);
    assert_eq!(given.len(), 1);
    assert_eq!(given[0].key.as_str(), APP_KEY);
    assert_eq!(given[0].facts.to_json()["level"], "minor");
}

/// 0.97.5 cannot be read, and `acme/infra` is past it: one run offers
/// 0.98.0 to it as ever, and to `acme/web-app` as held back.
#[test]
fn held_back_capture_beside_an_ordinary_one() {
    let mut repos = vec![
        web_app(DAY_AGO),
        Repo::new("acme/infra", vec![app_flake("0.97.5")], DAY_AGO),
    ];
    for repo in &mut repos {
        repo.unread[0].version = "0.97.5".into();
    }
    let given = offers_over(repos);
    let offered: Vec<(&str, serde_json::Value)> = given
        .iter()
        .map(|o| (o.key.as_str(), o.facts.to_json()["offered_to"].clone()))
        .collect();
    let held = format!("{APP_KEY}/held-back");
    assert_eq!(
        offered,
        [
            (APP_KEY, "acme/infra".into()),
            (held.as_str(), "acme/web-app".into()),
        ]
    );
}

#[test]
fn held_back_capture_has_words_where_there_are_no_notes() {
    for notes in [
        NotesAnswer::WroteNothing,
        NotesAnswer::Unread("lost".into()),
    ] {
        let mut repo = web_app(DAY_AGO);
        repo.notes = notes;
        let given = offers_over(vec![repo]);
        assert!(!given[0].raw.iter().any(|file| file.ends_with("notes.md")));
        let text = &given[0].excerpt.as_ref().unwrap().text;
        assert!(text.contains("There are two ways out."), "{text}");
    }
}

/// `acme/<repository>`'s flake, which takes cli's source at `v1.2.3`,
/// claimed at `flake.nix:4`, and, for each of `files`, the file of its
/// release for that system, claimed at the line beside it.
fn cli_reading(files: &[(&str, u32)], config: &str) -> Reading {
    let input = |label: String, says: String, line: u32| Declaration {
        description: "nix-flake".into(),
        location: format!("flake.lock#/nodes/{label}"),
        says,
        pin: Pin::Known("1.2.3".into()),
        label: Some(label),
        tag_scheme: Some(TagScheme::default()),
        range: None,
        claims: vec![format!("flake.nix:{line}")],
        upstream: None,
        registry: None,
        tool: None,
        revision: None,
    };
    let mut declarations = vec![input("cli".into(), "github:acme/cli/v1.2.3".into(), 4)];
    declarations.extend(files.iter().map(|(system, line)| {
        let url =
            format!("https://github.com/acme/cli/releases/download/v1.2.3/cli-{system}.tar.gz");
        input(format!("cli-{system}"), url, *line)
    }));
    Reading {
        config: Config::parse(config).unwrap(),
        ..reading_of(Identity::github("acme", "cli"), declarations)
    }
}

/// The source and the file move by one command, in the fact and in the
/// repository's own use alike.
#[test]
fn one_lock_capture_carries_one_move() {
    let drive = drive_of(
        vec![("acme/web-app", cli_reading(&[("x86_64-linux", 7)], ""))],
        &[release("1.3.0", NotesAnswer::Text("- a fix\n".into()))],
    );
    let raw = tempfile::tempdir().unwrap();
    let lines = drive_lines(&drive, raw.path());
    let offers = drive_offers(&lines);
    assert_eq!(offers.len(), 1);
    let moved = r"sed -i.orig -E -e '4s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '7s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock";
    assert_eq!(offers[0].facts.to_json()["move"], moved);
    let uses = raw
        .path()
        .join(offers[0].key.as_str())
        .join("repositories.json");
    let uses: serde_json::Value = serde_json::from_slice(&std::fs::read(uses).unwrap()).unwrap();
    assert_eq!(uses[0]["moves"], serde_json::json!([moved]));
}

/// The file of cli 1.3.0 for `x86_64-linux`.
const CLI_FILE: &str =
    "https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz";

/// A repository that takes cli: its name, the systems whose files of cli it
/// takes beside the source, its binding, and whether the file [`CLI_FILE`]
/// answered 404 to its scan.
type TakesCli<'a> = (&'a str, &'a [(&'a str, u32)], &'a str, bool);

/// The reports of `drive`.
fn cli_drive(drive: &[TakesCli]) -> Vec<RepositoryReport> {
    let cli = Identity::github("acme", "cli");
    let answers = BTreeMap::from([(
        cli.clone(),
        listed(
            "timber",
            vec![release("1.3.0", NotesAnswer::Text("- a fix\n".into()))],
        ),
    )]);
    let missing = vec![MissingFile {
        address: CLI_FILE.into(),
        reason: "HTTP 404".into(),
    }];
    drive
        .iter()
        .map(|(repository, files, config, waits)| RepositoryReport {
            repository: repository.to_string(),
            report: derive(
                &cli_reading(files, config),
                &answers,
                &BTreeMap::new(),
                &RunAccount {
                    missing_files: waits
                        .then(|| ((cli.clone(), "1.3.0".to_string()), missing.clone()))
                        .into_iter()
                        .collect(),
                    ..RunAccount::default()
                },
                &options(),
            ),
        })
        .collect()
}

/// Each key that a run offers, with the repositories it is offered to.
type Offered = Vec<(String, serde_json::Value)>;

/// What a run over `reports` offers, and what it fails, each with its why.
fn offered_and_failed(reports: &[RepositoryReport]) -> (Offered, Vec<(String, String)>) {
    let run = run(reports);
    let offered = run
        .captures
        .iter()
        .map(|c| {
            let to = c.offer.facts.to_json()["offered_to"].clone();
            (c.offer.key.as_str().to_string(), to)
        })
        .collect();
    let failed = run.failed.into_iter().map(|f| (f.what, f.why)).collect();
    (offered, failed)
}

const LINUX: &[(&str, u32)] = &[("x86_64-linux", 7)];
const CLI_1_3_0: &str = "release/github/acme/cli/1.3.0";

fn web_app_waits() -> (String, String) {
    (
        "pkg:github/acme/cli".into(),
        format!("acme/web-app: 1.3.0 waits for {CLI_FILE}: HTTP 404"),
    )
}

#[test]
fn missing_files_capture_waits_and_fails_the_package() {
    let web_app = |waits| cli_drive(&[("acme/web-app", LINUX, "", waits)]);
    assert_eq!(
        offered_and_failed(&web_app(true)),
        (vec![], vec![web_app_waits()])
    );
    assert_eq!(
        offered_and_failed(&web_app(false)),
        (
            vec![(CLI_1_3_0.into(), serde_json::json!("acme/web-app"))],
            vec![]
        )
    );
}

/// The one key would land for the repository that waits for nothing, and
/// never come to the other.
#[test]
fn missing_files_capture_waits_for_every_repository() {
    let both = |waits| {
        cli_drive(&[
            ("acme/web-app", LINUX, "", waits),
            ("acme/infra", &[], "", false),
        ])
    };
    assert_eq!(
        offered_and_failed(&both(true)),
        (vec![], vec![web_app_waits()])
    );
    assert_eq!(
        offered_and_failed(&both(false)),
        (
            vec![(
                CLI_1_3_0.into(),
                serde_json::json!(["acme/web-app", "acme/infra"])
            )],
            vec![]
        )
    );
}

#[test]
fn missing_files_capture_passes_over_one_that_ignores_it() {
    let ignoring = "[updates]\nignore = [\"pkg:github/acme/cli\"]\n";
    let drive = cli_drive(&[
        ("acme/web-app", LINUX, ignoring, true),
        ("acme/infra", &[], "", false),
    ]);
    assert_eq!(
        offered_and_failed(&drive),
        (
            vec![(CLI_1_3_0.into(), serde_json::json!("acme/infra"))],
            vec![]
        )
    );
}

/// The completion counts the package that waits, and the pack finds no
/// breach of it.
#[test]
fn missing_files_capture_passes_the_pack() {
    let raw = tempfile::tempdir().unwrap();
    let drive = cli_drive(&[("acme/web-app", LINUX, "", true)]);
    let lines = drive_lines(&drive, raw.path());
    let [Line::Done(done)] = lines.as_slice() else {
        panic!("{lines:?}")
    };
    assert_eq!((done.listed, done.failed.len()), (1, 1));
}
