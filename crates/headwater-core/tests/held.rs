//! The held state as the core keeps it: how a run's record is merged in,
//! and what it holds of each identity and lookup.

use std::collections::BTreeMap;

use headwater_core::held::{time_of, Asked, Failure, Held, HeldAnswer, Scan, Scanned};
use headwater_core::seams::{Listed, Listing, NotesAnswer};
use proptest::prelude::*;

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
