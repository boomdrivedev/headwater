//! The held state as the core keeps it: how a run's record is merged in,
//! what it holds of each identity and lookup, and which tiers it finds
//! due.

use std::collections::BTreeMap;
use std::path::PathBuf;

use headwater_core::config::Config;
use headwater_core::declaration::{Declaration, Dependency, Deps, Pin};
use headwater_core::held::{
    since, tiers, time_of, Acknowledgement, Failure, Findings, Found, FoundLookup, FoundPin,
    FoundRelease, FoundScan, Held, HeldAnswer, Recorded, TierScans, UnreadVersions, Word,
};
use headwater_core::report::Answered;
use headwater_core::seams::{BreakingVersion, Listed, Listing, NotesAnswer, UnreadVersion};
use headwater_core::store::{Memory, Store, Version};
use headwater_core::{Identity, Level, Reading, RepositoryState};
use proptest::prelude::*;
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime};

/// The revision of headwater that the fixtures' findings name.
const REVISION: &str = "9c1786a960ddfa50f30e8739c1130313336b0c18";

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
        headwater: REVISION.into(),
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
        revision: None,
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

const SLUICE: &str = "pkg:github/boomdrivedev/sluice";
const FLUME: &str = "pkg:github/boomdrivedev/flume";
const WORKTRUNK: &str = "pkg:github/max-sixty/worktrunk";

/// The tier `family`, of cadence a day, holding boomdrivedev's tools and
/// worktrunk, boomdrivedev's on timber's `stable`.
const FAMILY_ON_STABLE: &str = "[tiers.family]\ncadence = \"1d\"\nprefixes = [\"pkg:github/\"]\n\n[[timber]]\nprefixes = [\"pkg:github/boomdrivedev/\"]\nchannel = \"stable\"\n";

/// `family` was completely scanned an hour ago, and timber was unreached
/// for sluice since: `family` is not due, its times are worktrunk's, and a
/// run that scans it with timber unreached finds its scan complete.
#[test]
fn timber_at_once_due_ignores_an_unreached_timber() {
    let r = reading(FAMILY_ON_STABLE, &[SLUICE, WORKTRUNK]);
    let mut held = Held::default();
    held.apply(&scan_of(
        "2026-12-08T09:00:00Z",
        &[(SLUICE, true), (WORKTRUNK, true)],
    ));
    held.apply(&scan_of("2026-12-08T09:30:00Z", &[(SLUICE, false)]));
    assert_eq!(
        tiers(&r, &held, "2026-12-08T10:00:00Z")["family"],
        TierScans {
            newest: Some("2026-12-08T09:00:00Z".into()),
            last_complete: Some("2026-12-08T09:00:00Z".into()),
            due: false,
            due_at: Some("2026-12-09T09:00:00Z".into()),
        }
    );

    let unreached = [(
        Identity::parse(SLUICE).unwrap(),
        vec![Answered {
            lookup: "timber".into(),
            notes_lookup: None,
            listing: Listing::Unreached("connection refused".into()),
            asked_at: "2026-12-10T09:00:00Z".into(),
            held: None,
        }],
    )]
    .into();
    let found = headwater_core::held::findings(
        "boomdrivedev/headwater",
        &r,
        &["family".to_string()].into(),
        &unreached,
        &BTreeMap::new(),
        "2026-12-10T09:00:00Z",
        REVISION,
    );
    assert_eq!(
        found.dependencies[0].scanned,
        Some(FoundScan { complete: false })
    );
    assert!(found.tiers[0].complete, "{:?}", found.tiers);
}

/// flume, on timber's `stable`, joins `family` after its scan: no scan has
/// read it, and `family` is still not due.
#[test]
fn timber_at_once_due_ignores_a_tool_never_scanned() {
    let r = reading(FAMILY_ON_STABLE, &[SLUICE, WORKTRUNK, FLUME]);
    let mut held = Held::default();
    held.apply(&scan_of(
        "2026-12-08T09:00:00Z",
        &[(SLUICE, true), (WORKTRUNK, true)],
    ));
    let family = &tiers(&r, &held, "2026-12-08T10:00:00Z")["family"];
    assert!(!family.due, "{family:?}");
}

/// Every dependency of `family` is on timber's `stable`: it is due a minute
/// after a complete scan, with no time it falls due, and its times are its
/// dependencies'.
#[test]
fn timber_at_once_due_always_for_a_tier_of_timbers_packages_alone() {
    let r = reading(FAMILY_ON_STABLE, &[SLUICE, FLUME]);
    let mut held = Held::default();
    held.apply(&scan_of(
        "2026-12-08T09:00:00Z",
        &[(SLUICE, true), (FLUME, true)],
    ));
    assert_eq!(
        tiers(&r, &held, "2026-12-08T09:01:00Z")["family"],
        TierScans {
            newest: Some("2026-12-08T09:00:00Z".into()),
            last_complete: Some("2026-12-08T09:00:00Z".into()),
            due: true,
            due_at: None,
        }
    );
}

/// The binding names `github-releases` alone, so nothing asks timber about
/// sluice, and it has its tier's cadence as any other dependency has.
#[test]
fn timber_at_once_due_by_cadence_where_timber_is_not_bound() {
    let config =
        format!("{FAMILY_ON_STABLE}\n[binding]\nrelease_lookups = [\"github-releases\"]\n");
    let r = reading(&config, &[SLUICE]);
    let mut held = Held::default();
    held.apply(&scan_of("2026-12-08T09:00:00Z", &[(SLUICE, true)]));
    let family = &tiers(&r, &held, "2026-12-08T10:00:00Z")["family"];
    assert_eq!(family.due_at.as_deref(), Some("2026-12-09T09:00:00Z"));
    assert!(!family.due, "{family:?}");
    held.apply(&scan_of("2026-12-08T09:30:00Z", &[(SLUICE, false)]));
    assert!(tiers(&r, &held, "2026-12-08T10:00:00Z")["family"].due);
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

/// A reading of `identity` alone, pinned at `pin`, in the default tier.
fn pinned(identity: &str, pin: Pin) -> Reading {
    let mut r = reading("", &[identity]);
    r.deps.dependencies[0].declarations[0].pin = pin;
    r
}

/// npm's answer of `identity`, listing `versions`, each with `notes`.
fn npm_listing(
    identity: &str,
    versions: &[&str],
    notes: Option<&str>,
) -> BTreeMap<Identity, Vec<Answered>> {
    let listed = versions
        .iter()
        .map(|version| Listed {
            notes: notes.map(|text| {
                (
                    "github-release".to_string(),
                    headwater_core::seams::NotesAnswer::Text(text.to_string()),
                )
            }),
            ..release(version)
        })
        .collect();
    [(
        Identity::parse(identity).unwrap(),
        vec![Answered {
            lookup: "npm".into(),
            notes_lookup: notes.map(|_| "github-release".to_string()),
            listing: Listing::Listed(listed),
            asked_at: "2026-12-10T09:00:00Z".into(),
            held: None,
        }],
    )]
    .into()
}

/// The findings of one run of `reading`, which scanned the default tier.
fn findings_of(reading: &Reading, answers: &BTreeMap<Identity, Vec<Answered>>) -> Findings {
    headwater_core::held::findings(
        "boomdrivedev/headwater",
        reading,
        &["default".to_string()].into(),
        answers,
        &BTreeMap::new(),
        "2026-12-10T09:00:00Z",
        REVISION,
    )
}

/// npm lists 4.17.19, 4.17.20 and 4.17.21 of lodash, pinned at 4.17.20:
/// the run keeps 4.17.20, with no level, and 4.17.21 at level patch, and
/// not 4.17.19, with the pin the answer was asked at.
#[test]
fn sixty_three_a_scan_keeps_the_releases_at_and_after_the_pin() {
    let lodash = "pkg:npm/lodash";
    let r = pinned(lodash, Pin::Known("4.17.20".into()));
    let kept = findings_of(
        &r,
        &npm_listing(lodash, &["4.17.19", "4.17.20", "4.17.21"], None),
    );
    let found = &kept.dependencies[0];
    assert_eq!(found.scanned, Some(FoundScan { complete: true }));
    assert_eq!(found.pin.version.as_deref(), Some("4.17.20"));
    let npm = &found.lookups[0];
    assert_eq!(
        (npm.lookup.as_str(), npm.pin.as_deref()),
        ("npm", Some("4.17.20"))
    );
    let releases: Vec<(&str, Option<Level>)> = npm
        .releases
        .as_ref()
        .unwrap()
        .iter()
        .map(|r| (r.version.as_str(), r.level))
        .collect();
    assert_eq!(
        releases,
        vec![("4.17.20", None), ("4.17.21", Some(Level::Patch))]
    );
    assert_eq!(
        kept.tiers,
        vec![headwater_core::held::TierFound {
            name: "default".into(),
            complete: true
        }]
    );
}

/// A dependency whose pin is unknown: of npm's 1.0.0 and 2.0.0, the run
/// keeps 2.0.0 alone, with no level.
#[test]
fn three_an_unknown_pin_keeps_each_lookups_newest_release() {
    let identity = "pkg:npm/left-pad";
    let r = pinned(identity, Pin::Unknown("a range".into()));
    let kept = findings_of(&r, &npm_listing(identity, &["1.0.0", "2.0.0"], None));
    let found = &kept.dependencies[0];
    assert_eq!(found.pin.version, None);
    assert!(found.pin.unknown.is_some(), "{:?}", found.pin);
    let npm = &found.lookups[0];
    assert_eq!(npm.pin, None);
    let releases = npm.releases.as_ref().unwrap();
    assert_eq!(releases.len(), 1, "{releases:?}");
    assert_eq!(
        (releases[0].version.as_str(), releases[0].level),
        ("2.0.0", None)
    );
}

/// A release whose notes run to 40 KiB: the run's findings name the
/// release and hold none of its notes, though they name the notes lookup
/// that read them.
#[test]
fn c6_a_scan_keeps_no_notes() {
    let lodash = "pkg:npm/lodash";
    let notes = format!(
        "## 4.17.21\n{}",
        "a line of upstream's notes\n".repeat(1600)
    );
    assert!(notes.len() > 40 * 1024);
    let r = pinned(lodash, Pin::Known("4.17.20".into()));
    let kept = findings_of(&r, &npm_listing(lodash, &["4.17.21"], Some(&notes)));
    let npm = &kept.dependencies[0].lookups[0];
    assert_eq!(npm.notes_lookup.as_deref(), Some("github-release"));
    assert_eq!(npm.releases.as_ref().unwrap()[0].version, "4.17.21");
    let written = serde_json::to_string(&kept).unwrap();
    assert!(!written.contains("a line of upstream's notes"), "{written}");
    assert!(written.len() < 4096, "{} bytes", written.len());
}

/// Findings made by headwater at the fixtures' revision give that
/// revision as their `headwater`, and no version.
#[test]
fn thirty_one_a_scans_event_names_the_revision_that_made_it() {
    let lodash = "pkg:npm/lodash";
    let r = pinned(lodash, Pin::Known("4.17.20".into()));
    let kept = findings_of(&r, &npm_listing(lodash, &["4.17.21"], None));
    assert_eq!(kept.headwater, REVISION);
    let event = serde_json::to_value(&kept).unwrap();
    assert_eq!(event["headwater"], serde_json::json!(REVISION), "{event}");
}

/// What npm answered of lodash at the pin `pin`, listing `versions`, in a
/// complete run begun at `began`.
fn lodash_at(began: &str, pin: &str, versions: Vec<&str>) -> Recorded {
    findings(
        began,
        vec![dependency(
            "pkg:npm/lodash",
            true,
            vec![FoundLookup {
                pin: Some(pin.into()),
                ..lookup(began, "npm", Ok(versions))
            }],
        )],
    )
}

/// npm's kept answer of lodash was asked at 4.17.20 and lists 4.17.21 and
/// 4.17.22: a checkout pinning 4.17.21 within the tier's cadence finds the
/// tier not due, and the answer gives it 4.17.22 alone.
#[test]
fn sixty_three_a_kept_answer_stands_for_a_later_pin() {
    let mut held = Held::default();
    held.apply(&lodash_at(
        "2026-12-08T09:00:00Z",
        "4.17.20",
        vec!["4.17.20", "4.17.21", "4.17.22"],
    ));
    let mut r = reading(FAVORITES, &["pkg:npm/lodash"]);
    r.deps.dependencies[0].declarations[0].pin = Pin::Known("4.17.21".into());
    assert!(!tiers(&r, &held, "2026-12-08T10:00:00Z")["favorites"].due);
    let answers = held.answers(&r);
    let npm = &answers[&Identity::parse("pkg:npm/lodash").unwrap()][0];
    assert_eq!(npm.listing, Listing::Listed(vec![release("4.17.22")]));
    assert_eq!(npm.asked_at, "2026-12-08T09:00:00Z");
}

/// npm's only kept answer of lodash was asked at 4.17.21: a checkout
/// pinning 4.17.20 within the tier's cadence counts lodash as never
/// scanned, so its tier is due, and the answer gives it nothing.
#[test]
fn sixty_three_a_kept_answer_of_a_later_pin_leaves_the_tier_due() {
    let mut held = Held::default();
    held.apply(&lodash_at(
        "2026-12-08T09:00:00Z",
        "4.17.21",
        vec!["4.17.21", "4.17.22"],
    ));
    let mut r = reading(FAVORITES, &["pkg:npm/lodash"]);
    r.deps.dependencies[0].declarations[0].pin = Pin::Known("4.17.20".into());
    let favorites = &tiers(&r, &held, "2026-12-08T10:00:00Z")["favorites"];
    assert!(favorites.due, "{favorites:?}");
    assert_eq!(favorites.newest, None);
    assert!(held.answers(&r).is_empty());

    // The same answer stands for a checkout at its own pin.
    r.deps.dependencies[0].declarations[0].pin = Pin::Known("4.17.21".into());
    assert!(!tiers(&r, &held, "2026-12-08T10:00:00Z")["favorites"].due);
}

/// The schema sets on their branch `stable`, in a tier of their own.
const SCHEMAS_ON_STABLE: &str = "[tiers.schemas]\ncadence = \"1d\"\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\n\n[[git]]\nidentities = [\"pkg:github/boomdrivedev/schemas\"]\nbranch = \"stable\"\n";

/// The branch lookup's kept answer of the schema sets was asked at the
/// commit `3713d313…` and lists `stable`'s head `1a77e0c4…`: it stands
/// while the lock records `3713d313…`, and once the lock moves to another
/// commit it no longer stands, so the tier is due again.
#[test]
fn branch_pin_held_a_kept_answer_at_another_commit_does_not_stand() {
    const AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
    const HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";
    let schemas = "pkg:github/boomdrivedev/schemas";
    let mut held = Held::default();
    held.apply(&findings(
        "2026-12-08T09:00:00Z",
        vec![dependency(
            schemas,
            true,
            vec![FoundLookup {
                pin: Some(AT.into()),
                ..lookup("2026-12-08T09:00:00Z", "branch", Ok(vec![HEAD]))
            }],
        )],
    ));
    let mut r = reading(SCHEMAS_ON_STABLE, &[schemas]);
    let declared = &mut r.deps.dependencies[0].declarations[0];
    declared.pin = Pin::Unknown(format!("the input names the revision {AT}, not a tag"));
    declared.revision = Some(AT.into());
    assert_eq!(r.pin(&r.deps.dependencies[0]), Pin::Known(AT.into()));
    assert!(!tiers(&r, &held, "2026-12-08T10:00:00Z")["schemas"].due);
    let answers = held.answers(&r);
    let branch = &answers[&Identity::parse(schemas).unwrap()][0];
    assert_eq!(branch.listing, Listing::Listed(vec![release(HEAD)]));

    // The lock moves to another commit: the kept answer no longer stands.
    r.deps.dependencies[0].declarations[0].revision = Some(HEAD.into());
    let due = &tiers(&r, &held, "2026-12-08T10:00:00Z")["schemas"];
    assert!(due.due, "{due:?}");
    assert!(held.answers(&r).is_empty());
}

/// The findings of a run of sluice pinned at 0.97.2, where timber lists
/// 0.98.0 and says that `breaking` hold a breaking change.
fn sluice_found(breaking: &[&str]) -> Findings {
    let listed = Listed {
        breaking: breaking
            .iter()
            .map(|version| BreakingVersion {
                version: version.to_string(),
                notes: Some(NotesAnswer::Text(format!(
                    "### Breaking changes\n- What {version} broke\n"
                ))),
            })
            .collect(),
        ..release("0.98.0")
    };
    let answered = Answered {
        lookup: "timber".into(),
        notes_lookup: Some("timber".into()),
        listing: Listing::Listed(vec![listed]),
        asked_at: "2026-12-10T09:00:00Z".into(),
        held: None,
    };
    findings_of(
        &pinned(SLUICE, Pin::Known("0.97.2".into())),
        &[(Identity::parse(SLUICE).unwrap(), vec![answered])].into(),
    )
}

/// The one release that the run's event keeps.
fn kept_release(findings: &Findings) -> &FoundRelease {
    &findings.dependencies[0].lookups[0]
        .releases
        .as_ref()
        .unwrap()[0]
}

/// The release that the held state gives of sluice at `pin`.
fn held_release(findings: &Findings, pin: &str) -> Listed {
    let mut held = Held::default();
    held.apply(&Recorded::Scanned(findings.clone()));
    let answers = held.answers(&pinned(SLUICE, Pin::Known(pin.into())));
    let Listing::Listed(listed) = &answers[&Identity::parse(SLUICE).unwrap()][0].listing else {
        panic!("sluice is unreached")
    };
    listed[0].clone()
}

fn versions(listed: &Listed) -> Vec<&str> {
    listed.breaking.iter().map(|b| b.version.as_str()).collect()
}

#[test]
fn breaking_held_the_event_keeps_the_versions_since_the_pin() {
    let found = sluice_found(&["0.97.5", "0.90.0"]);
    let release = kept_release(&found);
    assert_eq!(release.level, Some(Level::Major));
    assert_eq!(release.upstream_facts["breaking"], r#"["0.97.5"]"#);
    let event = serde_json::to_string(&found).unwrap();
    assert!(!event.contains("What 0.97.5 broke"), "{event}");
}

#[test]
fn breaking_held_no_fact_where_none_breaks() {
    for breaking in [&[][..], &["0.90.0"]] {
        let found = sluice_found(breaking);
        let release = kept_release(&found);
        assert_eq!(release.level, Some(Level::Minor));
        assert_eq!(release.upstream_facts, BTreeMap::new());
    }
}

#[test]
fn breaking_held_a_later_pin_drops_the_break() {
    let found = sluice_found(&["0.97.5"]);
    assert_eq!(versions(&held_release(&found, "0.97.2")), ["0.97.5"]);
    assert_eq!(
        versions(&held_release(&found, "0.97.5")),
        Vec::<&str>::new()
    );
}

#[test]
fn breaking_held_never_an_upstream_fact_of_the_report() {
    let release = held_release(&sluice_found(&["0.97.5"]), "0.97.2");
    assert_eq!(release.upstream_facts, BTreeMap::new());
}

/// Why timber held back `release`, since it could not read `version`.
fn unread_of(release: &str, version: &str) -> String {
    format!(
        "{release} is not offered: timber could not say whether {version} holds a breaking \
         change: the store did not answer. You can also read what changed and move the pin by hand"
    )
}

/// One run about sluice: its repository, when it asked timber, the pin it
/// asked at, and the releases timber listed or why it was not reached.
type Asked<'a> = (&'a str, &'a str, &'a str, Result<Vec<&'a str>, &'a str>);

/// What the drive's store holds of sluice once `runs` are recorded.
fn reads_of(runs: &[Asked<'_>]) -> UnreadVersions {
    let store = Memory::default();
    let mut recorded: BTreeMap<&str, u64> = BTreeMap::new();
    for (repository, at, pin, answer) in runs {
        let Recorded::Scanned(mut run) = asked(at, SLUICE, "timber", answer.clone()) else {
            unreachable!()
        };
        run.repository = repository.to_string();
        run.dependencies[0].lookups[0].pin = Some(pin.to_string());
        let version = recorded.entry(repository).or_default();
        store
            .record(repository, Version(*version), &Recorded::Scanned(run))
            .unwrap();
        *version += 1;
    }
    store.unread_versions(SLUICE, "timber").unwrap()
}

/// Since when `version` of sluice could not be read, for a run at `now`
/// that cannot read it, after `runs`.
fn since_when(runs: &[Asked<'_>], version: &str, now: &str) -> String {
    let reading = pinned(SLUICE, Pin::Known("0.97.2".into()));
    let rules = reading.rules(&reading.deps.dependencies[0]);
    let unread = [UnreadVersion {
        version: version.into(),
        reason: "the store did not answer".into(),
    }];
    since(rules, &unread, &reads_of(runs), now)
}

const NINE: &str = "2026-12-08T09:00:00Z";
const TEN: &str = "2026-12-08T10:00:00Z";
const FIFTEEN: &str = "2026-12-08T15:00:00Z";

#[test]
fn held_back_since_another_repositorys_run() {
    let lost = unread_of("0.98.0", "0.97.5");
    let runs = [("acme/infra", NINE, "0.97.2", Err(lost.as_str()))];
    assert_eq!(since_when(&runs, "0.97.5", FIFTEEN), NINE);
    // It could read another version, and none was read before the first run.
    assert_eq!(since_when(&runs, "0.97.6", FIFTEEN), FIFTEEN);
    assert_eq!(since_when(&[], "0.97.5", FIFTEEN), FIFTEEN);
}

/// Unread on 1 December, read by the next run, and unread on 20 December:
/// the first run counts no more, whichever repository's run read it.
#[test]
fn held_back_since_starts_again_once_read() {
    let lost = unread_of("0.98.0", "0.97.5");
    let now = "2026-12-20T09:00:00Z";
    for reader in ["acme/infra", "acme/web-app"] {
        let runs = [
            (
                "acme/infra",
                "2026-12-01T09:00:00Z",
                "0.97.2",
                Err(lost.as_str()),
            ),
            (reader, "2026-12-01T10:00:00Z", "0.97.2", Ok(vec!["0.98.0"])),
        ];
        assert_eq!(since_when(&runs, "0.97.5", now), now);
    }
}

/// 0.97.5 could not be read with `stable` at 0.98.0, and cannot with it at
/// 0.99.0: the same version, so the same time.
#[test]
fn held_back_since_stands_when_the_channel_moves() {
    let (old, new) = (unread_of("0.98.0", "0.97.5"), unread_of("0.99.0", "0.97.5"));
    let runs = [
        ("acme/web-app", NINE, "0.97.2", Err(old.as_str())),
        ("acme/web-app", TEN, "0.97.2", Err(new.as_str())),
    ];
    assert_eq!(since_when(&runs, "0.97.5", FIFTEEN), NINE);
}

#[test]
fn held_back_since_passes_over_another_failure() {
    let lost = unread_of("0.98.0", "0.97.5");
    let runs = [
        ("acme/web-app", NINE, "0.97.2", Err(lost.as_str())),
        (
            "acme/web-app",
            TEN,
            "0.97.2",
            Err("nothing answers at timber's address"),
        ),
    ];
    assert_eq!(since_when(&runs, "0.97.5", FIFTEEN), NINE);
}

/// An answer says nothing of a version that its pin is at or past, nor of
/// one after every release it lists.
#[test]
fn held_back_since_is_not_ended_by_an_answer_past_the_version() {
    let lost = unread_of("0.98.0", "0.97.5");
    for (pin, listed) in [
        ("0.97.5", "0.98.0"),
        ("0.97.6", "0.98.0"),
        ("0.97.2", "0.97.4"),
    ] {
        let runs = [
            ("acme/web-app", NINE, "0.97.2", Err(lost.as_str())),
            ("acme/infra", TEN, pin, Ok(vec![listed])),
        ];
        assert_eq!(since_when(&runs, "0.97.5", FIFTEEN), NINE, "{pin} {listed}");
    }
}

proptest! {
    /// Whatever the runs before and after it, on hosts whose clocks differ,
    /// the time is never after the run's own, and is that of a run that
    /// could not read the version, or the run's own.
    #[test]
    fn held_back_since_is_never_after_the_run(
        hours in proptest::collection::btree_map(0u32..24, (0usize..3, 0usize..2), 0..8),
        now in 0u32..24,
    ) {
        let at = |hour: &u32| format!("2026-12-08T{hour:02}:00:00Z");
        let lost = unread_of("0.98.0", "0.97.5");
        let times: Vec<String> = hours.keys().map(at).collect();
        let runs: Vec<Asked<'_>> = times
            .iter()
            .zip(hours.values())
            .map(|(at, (answer, repository))| {
                let answer = [Err(lost.as_str()), Err("nothing answers"), Ok(vec!["0.98.0"])]
                    [*answer]
                    .clone();
                (["acme/web-app", "acme/infra"][*repository], at.as_str(), "0.97.2", answer)
            })
            .collect();
        let now = at(&now);
        let given = since_when(&runs, "0.97.5", &now);
        prop_assert!(given <= now);
        let of_a_run = runs
            .iter()
            .any(|(_, at, _, answer)| *at == given && *answer == Err(lost.as_str()));
        prop_assert!(given == now || of_a_run);
    }
}
