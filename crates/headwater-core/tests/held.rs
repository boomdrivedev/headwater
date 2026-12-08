//! The held state as the core keeps it: how a run's record is merged in,
//! what it holds of each identity and lookup, and which tiers it finds
//! due.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::held::{
    tiers, time_of, Asked, Failure, Held, HeldAnswer, Scan, Scanned, TierScans,
};
use headwater_core::report::Answered;
use headwater_core::seams::{Listed, Listing, NotesAnswer};
use headwater_core::{Identity, Reading, RepositoryState};
use proptest::prelude::*;
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

fn release(version: &str) -> Listed {
    Listed {
        tag: version.to_string(),
        version: version.to_string(),
        date: Some("2026-11-19T10:12:00Z".into()),
        link: format!("https://example.invalid/{version}"),
        prerelease: Some(false),
        withdrawn: false,
        notes: Some((
            "fixture".into(),
            NotesAnswer::Text(format!("## {version}\n")),
        )),
        upstream_facts: BTreeMap::new(),
    }
}

/// A run that began at `began` and asked `lookup` about `identity` alone.
fn asked(began: &str, identity: &str, lookup: &str, listing: Listing) -> Scan {
    let complete = matches!(listing, Listing::Listed(_));
    Scan {
        began: began.into(),
        identities: [(
            identity.to_string(),
            Scanned {
                lookups: [(
                    lookup.to_string(),
                    Asked {
                        notes_lookup: None,
                        listing,
                    },
                )]
                .into(),
                complete,
            },
        )]
        .into(),
    }
}

/// npm listed lodash yesterday and is unreached for it today: the held
/// state keeps yesterday's listing, with the failure beside it.
#[test]
fn sixty_four_a_failure_never_erases_the_last_answer() {
    let lodash = "pkg:npm/lodash";
    let mut held = Held::default();
    held.record(&asked(
        "2026-12-07T09:00:00Z",
        lodash,
        "npm",
        Listing::Listed(vec![release("4.17.21")]),
    ));
    held.record(&asked(
        "2026-12-08T09:00:00Z",
        lodash,
        "npm",
        Listing::Unreached("HTTP 502".into()),
    ));
    let kept = &held.identities[lodash];
    let npm = &kept.lookups["npm"];
    assert_eq!(
        npm.answer,
        Some(HeldAnswer {
            asked_at: "2026-12-07T09:00:00Z".into(),
            notes_lookup: None,
            releases: vec![release("4.17.21")],
        })
    );
    assert_eq!(
        npm.failed,
        Some(Failure {
            asked_at: "2026-12-08T09:00:00Z".into(),
            reason: "HTTP 502".into(),
        })
    );
    let newest = kept.scans.newest.as_ref().unwrap();
    assert_eq!(
        (newest.began.as_str(), newest.complete),
        ("2026-12-08T09:00:00Z", false)
    );
    assert_eq!(
        kept.scans.last_complete.as_deref(),
        Some("2026-12-07T09:00:00Z")
    );
}

/// A time among a few hours of one day, so two runs often begin at one
/// time, spelt in UTC or at an offset.
fn began() -> impl Strategy<Value = String> {
    (0u32..4, any::<bool>()).prop_map(|(hour, offset)| {
        if offset {
            format!("2026-12-08T{:02}:00:00+01:00", hour + 1)
        } else {
            format!("2026-12-08T{hour:02}:00:00Z")
        }
    })
}

fn listing() -> impl Strategy<Value = Listing> {
    prop_oneof![
        prop::collection::vec(prop::sample::select(vec!["1.0.0", "1.1.0", "2.0.0"]), 0..3)
            .prop_map(|versions| Listing::Listed(versions.into_iter().map(release).collect())),
        prop::sample::select(vec!["HTTP 502", "HTTP 503"])
            .prop_map(|reason| Listing::Unreached(reason.into())),
    ]
}

fn scanned() -> impl Strategy<Value = Scanned> {
    (
        prop::collection::btree_map(
            prop::sample::select(vec!["npm", "github-releases"]),
            (proptest::option::of(Just("fixture")), listing()),
            0..3,
        ),
        any::<bool>(),
    )
        .prop_map(|(lookups, complete)| Scanned {
            lookups: lookups
                .into_iter()
                .map(|(lookup, (notes, listing))| {
                    (
                        lookup.to_string(),
                        Asked {
                            notes_lookup: notes.map(str::to_string),
                            listing,
                        },
                    )
                })
                .collect(),
            complete,
        })
}

fn scan() -> impl Strategy<Value = Scan> {
    (
        began(),
        prop::collection::btree_map(
            prop::sample::select(vec!["pkg:npm/lodash", "pkg:github/boomdrivedev/sluice"]),
            scanned(),
            0..3,
        ),
    )
        .prop_map(|(began, identities)| Scan {
            began,
            identities: identities
                .into_iter()
                .map(|(identity, scanned)| (identity.to_string(), scanned))
                .collect(),
        })
}

proptest! {
    /// Two runs' records, recorded in either order, give one held state,
    /// which holds for each identity and lookup the later run's listing
    /// and a failure only where it is later than that listing.
    #[test]
    fn thirty_records_in_either_order_keep_the_later_answer(
        start in prop::collection::vec(scan(), 0..2),
        first in scan(),
        second in scan(),
    ) {
        let mut held = Held::default();
        for scan in &start {
            held.record(scan);
        }
        let mut one = held.clone();
        one.record(&first);
        one.record(&second);
        let mut other = held;
        other.record(&second);
        other.record(&first);
        prop_assert_eq!(&one, &other);

        let runs: Vec<&Scan> = start.iter().chain([&first, &second]).collect();
        for (identity, kept) in &one.identities {
            for (lookup, held) in &kept.lookups {
                let answers = |listed: bool| {
                    runs.iter()
                        .filter_map(|run| {
                            let asked = run.identities.get(identity)?.lookups.get(lookup)?;
                            (matches!(asked.listing, Listing::Listed(_)) == listed)
                                .then(|| time_of(&run.began))
                        })
                        .max()
                };
                let listed = answers(true);
                let failed = answers(false);
                prop_assert_eq!(
                    held.answer.as_ref().map(|a| time_of(&a.asked_at)),
                    listed
                );
                let kept_failure = failed.filter(|f| listed.is_none_or(|l| *f > l));
                prop_assert_eq!(
                    held.failed.as_ref().map(|f| time_of(&f.asked_at)),
                    kept_failure
                );
            }
        }
    }
}

/// A reading of each identity at 1.0.0 under the tiers declaration
/// `config`.
fn reading(config: &str, identities: &[&str]) -> Reading {
    let declared = Declaration {
        description: "fixture".into(),
        location: "fixture.lock".into(),
        says: "1.0.0".into(),
        pin: Pin::Known("1.0.0".into()),
        label: None,
        tag_scheme: None,
        range: None,
        claims: vec![],
        upstream: None,
        registry: None,
        tool: None,
    };
    Reading {
        state: RepositoryState {
            path: PathBuf::from("/work/fixture"),
            commit: Some("4f2e9c1".into()),
            changes: false,
        },
        deps: Deps {
            dependencies: identities
                .iter()
                .map(|identity| Dependency {
                    identity: Identity::parse(identity).unwrap(),
                    declarations: vec![declared.clone()],
                })
                .collect(),
            unread: vec![],
        },
        config: Config::parse(config).unwrap(),
        descriptions: vec!["fixture".into()],
    }
}

/// A run that began at `began` and scanned each identity, completely or
/// not, asking no lookup.
fn scan_of(began: &str, identities: &[(&str, bool)]) -> Scan {
    Scan {
        began: began.into(),
        identities: identities
            .iter()
            .map(|(identity, complete)| {
                (
                    identity.to_string(),
                    Scanned {
                        lookups: BTreeMap::new(),
                        complete: *complete,
                    },
                )
            })
            .collect(),
    }
}

const FAVORITES: &str =
    "[tiers.favorites]\ncadence = \"1d\"\nidentities = [\"pkg:npm/lodash\", \"pkg:npm/react\"]\n";

/// A held state that holds no scan finds every tier due; and a tier
/// completely scanned an hour ago is due again once it names a
/// dependency no scan has read.
#[test]
fn vocabulary_due_when_a_dependency_was_never_scanned() {
    let r = reading(
        FAVORITES,
        &["pkg:npm/lodash", "pkg:npm/react", "pkg:npm/vue"],
    );
    let found = tiers(&r, &Held::default(), "2026-12-08T10:00:00Z");
    assert!(found.values().all(|t| t.due), "{found:?}");
    assert_eq!(
        found.keys().collect::<Vec<_>>(),
        vec!["default", "favorites"]
    );

    let family = "[tiers.family]\ncadence = \"1d\"\nprefixes = [\"pkg:github/boomdrivedev/\"]\n";
    let mut held = Held::default();
    held.record(&scan_of(
        "2026-12-08T09:00:00Z",
        &[("pkg:github/boomdrivedev/sluice", true)],
    ));
    let before = reading(family, &["pkg:github/boomdrivedev/sluice"]);
    assert!(!tiers(&before, &held, "2026-12-08T10:00:00Z")["family"].due);
    let gained = reading(
        family,
        &[
            "pkg:github/boomdrivedev/sluice",
            "pkg:github/boomdrivedev/flume",
        ],
    );
    assert!(tiers(&gained, &held, "2026-12-08T10:00:00Z")["family"].due);
}

/// A tier whose newest scan of one dependency was incomplete is due,
/// though its last complete scan is within its cadence.
#[test]
fn vocabulary_due_when_its_newest_scan_was_incomplete() {
    let r = reading(FAVORITES, &["pkg:npm/lodash", "pkg:npm/react"]);
    let mut held = Held::default();
    held.record(&scan_of(
        "2026-12-08T08:00:00Z",
        &[("pkg:npm/lodash", true), ("pkg:npm/react", true)],
    ));
    held.record(&scan_of(
        "2026-12-08T09:00:00Z",
        &[("pkg:npm/lodash", false), ("pkg:npm/react", true)],
    ));
    let favorites = &tiers(&r, &held, "2026-12-08T10:00:00Z")["favorites"];
    assert_eq!(
        favorites,
        &TierScans {
            newest: Some("2026-12-08T09:00:00Z".into()),
            last_complete: Some("2026-12-08T08:00:00Z".into()),
            due: true,
            due_at: None,
        }
    );
}

/// Two tiers that name one dependency outright both stay due, though it
/// was scanned an hour ago with a cadence of seven days.
#[test]
fn vocabulary_due_while_two_tiers_name_one_alike() {
    let twins = "[tiers.twin]\ncadence = \"7d\"\nidentities = [\"pkg:github/max-sixty/worktrunk\"]\n\n[tiers.other-twin]\ncadence = \"7d\"\nidentities = [\"pkg:github/max-sixty/worktrunk\"]\n";
    let r = reading(twins, &["pkg:github/max-sixty/worktrunk"]);
    let mut held = Held::default();
    held.record(&scan_of(
        "2026-12-08T09:00:00Z",
        &[("pkg:github/max-sixty/worktrunk", true)],
    ));
    let found = tiers(&r, &held, "2026-12-08T10:00:00Z");
    assert!(found["twin"].due && found["other-twin"].due, "{found:?}");
}

/// A tier of container images alone, which no release lookup knows, is
/// scanned completely though no lookup was asked, and is not due within
/// its cadence.
#[test]
fn vocabulary_due_never_kept_by_one_known_to_no_lookup() {
    let images = "[tiers.images]\ncadence = \"1d\"\nprefixes = [\"pkg:docker/\"]\n";
    let r = reading(images, &["pkg:docker/library/node"]);
    let mut held = Held::default();
    held.record(&scan_of(
        "2026-12-08T09:00:00Z",
        &[("pkg:docker/library/node", true)],
    ));
    let found = &tiers(&r, &held, "2026-12-08T10:00:00Z")["images"];
    assert!(!found.due, "{found:?}");
    assert_eq!(found.due_at.as_deref(), Some("2026-12-09T09:00:00Z"));
}

proptest! {
    /// A tier every dependency of which was completely scanned is due
    /// exactly when the time asked is at or past its last complete scan
    /// plus its cadence, and otherwise falls due then.
    #[test]
    fn vocabulary_due_exactly_when_its_cadence_has_passed(
        count in 1i64..500,
        unit in prop::sample::select(vec![('h', 1i64), ('d', 24), ('w', 168)]),
        last in 0i64..2_000_000,
        later in -40_000_000i64..40_000_000,
    ) {
        let config = format!(
            "[tiers.favorites]\ncadence = \"{count}{}\"\nidentities = [\"pkg:npm/lodash\"]\n",
            unit.0
        );
        let r = reading(&config, &["pkg:npm/lodash"]);
        let epoch = OffsetDateTime::parse("2026-01-01T00:00:00Z", &Rfc3339).unwrap();
        let last = epoch + Duration::minutes(last);
        let at = last + Duration::seconds(later);
        let spell = |t: OffsetDateTime| t.format(&Rfc3339).unwrap();
        let mut held = Held::default();
        held.record(&scan_of(&spell(last), &[("pkg:npm/lodash", true)]));
        let found = &tiers(&r, &held, &spell(at))["favorites"];
        let falls_due = last + Duration::hours(count * unit.1);
        prop_assert_eq!(found.due, at >= falls_due);
        prop_assert_eq!(
            found.due_at.clone(),
            (at < falls_due).then(|| spell(falls_due))
        );
        prop_assert_eq!(found.last_complete.clone(), Some(spell(last)));
    }
}

/// What is held is given as each lookup's answer: lodash's failure of
/// today with yesterday's listing beside it, react's listing with its
/// time, and no answer of a lookup the binding does not bind.
#[test]
fn sixty_four_answers_give_the_last_listing_beside_a_failure() {
    let mut held = Held::default();
    held.record(&asked(
        "2026-12-07T09:00:00Z",
        "pkg:npm/lodash",
        "npm",
        Listing::Listed(vec![release("4.17.21")]),
    ));
    held.record(&asked(
        "2026-12-08T09:00:00Z",
        "pkg:npm/lodash",
        "npm",
        Listing::Unreached("HTTP 502".into()),
    ));
    held.record(&asked(
        "2026-12-08T09:00:00Z",
        "pkg:npm/react",
        "npm",
        Listing::Listed(vec![release("19.0.0")]),
    ));
    held.record(&asked(
        "2026-12-01T09:00:00Z",
        "pkg:npm/react",
        "deps-dev",
        Listing::Listed(vec![release("18.3.1")]),
    ));
    let r = reading(
        "[binding]\nrelease_lookups = [\"npm\"]\n",
        &["pkg:npm/lodash", "pkg:npm/react", "pkg:npm/vue"],
    );
    let answers = held.answers(&r);
    assert_eq!(
        answers.keys().map(ToString::to_string).collect::<Vec<_>>(),
        vec!["pkg:npm/lodash", "pkg:npm/react"]
    );
    let lodash = &answers[&Identity::parse("pkg:npm/lodash").unwrap()];
    assert_eq!(
        lodash,
        &vec![Answered {
            lookup: "npm".into(),
            notes_lookup: None,
            listing: Listing::Unreached("HTTP 502".into()),
            asked_at: "2026-12-08T09:00:00Z".into(),
            held: Some(HeldAnswer {
                asked_at: "2026-12-07T09:00:00Z".into(),
                notes_lookup: None,
                releases: vec![release("4.17.21")],
            }),
        }]
    );
    let react = &answers[&Identity::parse("pkg:npm/react").unwrap()];
    assert_eq!(
        react,
        &vec![Answered {
            lookup: "npm".into(),
            notes_lookup: None,
            listing: Listing::Listed(vec![release("19.0.0")]),
            asked_at: "2026-12-08T09:00:00Z".into(),
            held: None,
        }]
    );
}
