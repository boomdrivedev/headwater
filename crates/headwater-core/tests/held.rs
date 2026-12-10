//! The held state as the core keeps it: how a run's record is merged in,
//! what it holds of each identity and lookup, and which tiers it finds
//! due.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::held::{
    tiers, time_of, Acknowledgement, Failure, Findings, Found, FoundLookup, FoundPin, FoundRelease,
    FoundScan, Held, HeldAnswer, Recorded, TierScans, Word,
};
use headwater_core::report::Answered;
use headwater_core::seams::{Listed, Listing};
use headwater_core::{Identity, Reading, RepositoryState};
use proptest::prelude::*;
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

/// A release as a run's findings keep it.
fn found(version: &str) -> FoundRelease {
    FoundRelease {
        version: version.to_string(),
        tag: version.to_string(),
        date: Some("2026-11-19T10:12:00Z".into()),
        link: format!("https://example.invalid/{version}"),
        prerelease: Some(false),
        withdrawn: false,
        level: None,
        upstream_facts: BTreeMap::new(),
    }
}

/// A release as the held state gives it, with no notes.
fn release(version: &str) -> Listed {
    found(version).listed()
}

/// A lookup's answer in a run asked at `began` and the pin 1.0.0: the
/// releases `listed`, or the failure `failed`.
fn lookup(began: &str, lookup: &str, answer: Result<Vec<&str>, &str>) -> FoundLookup {
    let (releases, failed) = match answer {
        Ok(versions) => (Some(versions.into_iter().map(found).collect()), None),
        Err(reason) => (None, Some(reason.to_string())),
    };
    FoundLookup {
        lookup: lookup.to_string(),
        asked_at: began.to_string(),
        pin: Some("1.0.0".into()),
        notes_lookup: None,
        releases,
        failed,
    }
}

/// A dependency of a run's findings, pinned at 1.0.0, scanned completely
/// or not, with the lookups asked of it.
fn dependency(identity: &str, complete: bool, lookups: Vec<FoundLookup>) -> Found {
    Found {
        identity: identity.to_string(),
        labels: vec![],
        tier: Some("default".into()),
        pin: FoundPin {
            version: Some("1.0.0".into()),
            unknown: None,
        },
        unread: None,
        scanned: Some(FoundScan { complete }),
        advisories: vec![],
        lookups,
    }
}

/// A run's findings, begun at `began`, of each dependency.
fn findings(began: &str, dependencies: Vec<Found>) -> Recorded {
    Recorded::Scanned(Findings {
        repository: "boomdrivedev/headwater".into(),
        began: began.into(),
        commit: Some("4f2e9c1".into()),
        uncommitted: false,
        headwater: "0.0.0".into(),
        tiers: vec![],
        dependencies,
    })
}

/// A run that began at `began` and asked `name` about `identity` alone.
fn asked(began: &str, identity: &str, name: &str, answer: Result<Vec<&str>, &str>) -> Recorded {
    let complete = answer.is_ok();
    findings(
        began,
        vec![dependency(
            identity,
            complete,
            vec![lookup(began, name, answer)],
        )],
    )
}

/// npm listed lodash yesterday and is unreached for it today: the held
/// state keeps yesterday's listing, with the pin it was asked at, and the
/// failure beside it.
#[test]
fn sixty_four_a_failure_never_erases_the_last_answer() {
    let lodash = "pkg:npm/lodash";
    let mut held = Held::default();
    held.apply(&asked(
        "2026-12-07T09:00:00Z",
        lodash,
        "npm",
        Ok(vec!["4.17.21"]),
    ));
    held.apply(&asked(
        "2026-12-08T09:00:00Z",
        lodash,
        "npm",
        Err("HTTP 502"),
    ));
    let kept = &held.identities[lodash];
    let npm = &kept.lookups["npm"];
    assert_eq!(
        npm.answer,
        Some(HeldAnswer {
            asked_at: "2026-12-07T09:00:00Z".into(),
            pin: Some("1.0.0".into()),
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

/// A lookup's answer: some of three releases, or one of two failures.
fn answer() -> impl Strategy<Value = Result<Vec<&'static str>, &'static str>> {
    prop_oneof![
        prop::collection::vec(prop::sample::select(vec!["1.0.0", "1.1.0", "2.0.0"]), 0..3)
            .prop_map(Ok),
        prop::sample::select(vec!["HTTP 502", "HTTP 503"]).prop_map(Err),
    ]
}

/// One run's findings, or a person's word on a release.
fn recorded() -> impl Strategy<Value = Recorded> {
    let scanned = (
        began(),
        prop::collection::btree_map(
            prop::sample::select(vec!["pkg:npm/lodash", "pkg:github/boomdrivedev/sluice"]),
            (
                prop::collection::btree_map(
                    prop::sample::select(vec!["npm", "github-releases"]),
                    (proptest::option::of(Just("fixture")), answer()),
                    0..3,
                ),
                any::<bool>(),
            ),
            0..3,
        ),
    )
        .prop_map(|(began, identities)| {
            let dependencies = identities
                .into_iter()
                .map(|(identity, (lookups, complete))| {
                    let lookups = lookups
                        .into_iter()
                        .map(|(name, (notes, answer))| FoundLookup {
                            notes_lookup: notes.map(str::to_string),
                            ..lookup(&began, name, answer)
                        })
                        .collect();
                    dependency(identity, complete, lookups)
                })
                .collect();
            findings(&began, dependencies)
        });
    let acknowledged = (
        began(),
        prop::sample::select(vec!["1.1.0", "2.0.0"]),
        prop::sample::select(vec![Word::Dismissed, Word::Skipped, Word::Withdrawn]),
        prop::sample::select(vec!["Ada", "Grace"]),
    )
        .prop_map(|(at, version, word, by)| {
            Recorded::Acknowledged(Acknowledgement {
                repository: "boomdrivedev/headwater".into(),
                identity: "pkg:npm/lodash".into(),
                version: version.into(),
                word,
                by: by.into(),
                at,
            })
        });
    prop_oneof![3 => scanned, 1 => acknowledged]
}

/// Each lookup's answers of `identity` and `name` in `runs`, listed or
/// failed, by when each was asked.
fn asked_at(
    runs: &[&Recorded],
    identity: &str,
    name: &str,
    listed: bool,
) -> Option<OffsetDateTime> {
    runs.iter()
        .filter_map(|run| match run {
            Recorded::Scanned(findings) => Some(findings),
            Recorded::Acknowledged(_) => None,
        })
        .flat_map(|findings| &findings.dependencies)
        .filter(|found| found.identity == identity)
        .flat_map(|found| &found.lookups)
        .filter(|asked| asked.lookup == name && asked.releases.is_some() == listed)
        .filter_map(|asked| time_of(&asked.asked_at))
        .max()
}

proptest! {
    /// Two runs' findings, applied in either order, give one held state,
    /// which holds for each identity and lookup the later run's listing
    /// and a failure only where it is later than that listing, and every
    /// acknowledgement given.
    #[test]
    fn thirty_records_in_either_order_keep_the_later_answer(
        start in prop::collection::vec(recorded(), 0..2),
        first in recorded(),
        second in recorded(),
    ) {
        let mut held = Held::default();
        for recorded in &start {
            held.apply(recorded);
        }
        let mut one = held.clone();
        one.apply(&first);
        one.apply(&second);
        let mut other = held;
        other.apply(&second);
        other.apply(&first);
        prop_assert_eq!(&one, &other);

        let runs: Vec<&Recorded> = start.iter().chain([&first, &second]).collect();
        for (identity, kept) in &one.identities {
            for (name, held) in &kept.lookups {
                let listed = asked_at(&runs, identity, name, true);
                let failed = asked_at(&runs, identity, name, false);
                prop_assert_eq!(
                    held.answer.as_ref().map(|a| time_of(&a.asked_at)),
                    listed.map(Some)
                );
                let kept_failure = failed.filter(|f| listed.is_none_or(|l| *f > l));
                prop_assert_eq!(
                    held.failed.as_ref().map(|f| time_of(&f.asked_at)),
                    kept_failure.map(Some)
                );
            }
        }
        let given = runs
            .iter()
            .filter(|run| matches!(run, Recorded::Acknowledged(_)))
            .count();
        prop_assert_eq!(one.acknowledgements.len(), given);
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
fn scan_of(began: &str, identities: &[(&str, bool)]) -> Recorded {
    findings(
        began,
        identities
            .iter()
            .map(|(identity, complete)| dependency(identity, *complete, vec![]))
            .collect(),
    )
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
    held.apply(&scan_of(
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
    held.apply(&scan_of(
        "2026-12-08T08:00:00Z",
        &[("pkg:npm/lodash", true), ("pkg:npm/react", true)],
    ));
    held.apply(&scan_of(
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
    held.apply(&scan_of(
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
    held.apply(&scan_of(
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
        held.apply(&scan_of(&spell(last), &[("pkg:npm/lodash", true)]));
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
    held.apply(&asked(
        "2026-12-07T09:00:00Z",
        "pkg:npm/lodash",
        "npm",
        Ok(vec!["4.17.21"]),
    ));
    held.apply(&asked(
        "2026-12-08T09:00:00Z",
        "pkg:npm/lodash",
        "npm",
        Err("HTTP 502"),
    ));
    held.apply(&asked(
        "2026-12-08T09:00:00Z",
        "pkg:npm/react",
        "npm",
        Ok(vec!["19.0.0"]),
    ));
    held.apply(&asked(
        "2026-12-01T09:00:00Z",
        "pkg:npm/react",
        "deps-dev",
        Ok(vec!["18.3.1"]),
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
                pin: Some("1.0.0".into()),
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
