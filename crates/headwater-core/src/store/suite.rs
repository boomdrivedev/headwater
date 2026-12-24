//! The store's seam suite: one function over any store, which the fake
//! `Memory` and headwater's store for each drive run alike
//! (`a-fake-is-proved-by-its-seams-suite-alone`). Each case reads back
//! what the fold of the events recorded gives, [`Held::apply`], so a
//! profile that keeps tables holds them to the core's one fold.

use std::collections::BTreeMap;
use std::sync::Barrier;

use crate::held::{
    Acknowledgement, Findings, Found, FoundLookup, FoundPin, FoundRelease, FoundScan, Held,
    Recorded, UnreadRun, UnreadVersions, Word,
};
use crate::store::{Store, Version, WriteError};

/// The repository each case records for.
pub const REPOSITORY: &str = "boomdrivedev/headwater";

/// Another repository of the drive, whose events never move the first's
/// version.
const OTHER: &str = "boomdrivedev/sluice";

fn release(version: &str) -> FoundRelease {
    FoundRelease {
        version: version.to_string(),
        tag: format!("v{version}"),
        date: Some("2026-11-19T10:12:00Z".to_string()),
        link: format!("https://example.invalid/v{version}"),
        prerelease: Some(false),
        withdrawn: false,
        level: None,
        upstream_facts: BTreeMap::from([("channel".to_string(), "\"stable\"".to_string())]),
    }
}

/// A run that began at `began` and asked each lookup about its identity,
/// pinned at 0.1.0, each listing the version given or failing with the
/// reason given. A dependency whose every lookup answered is complete.
pub fn run(began: &str, asked: &[(&str, &str, Result<&str, &str>)]) -> Recorded {
    let mut dependencies: Vec<Found> = Vec::new();
    for (identity, lookup, answer) in asked {
        let at = match dependencies.iter().position(|d| d.identity == *identity) {
            Some(at) => at,
            None => {
                dependencies.push(Found {
                    identity: identity.to_string(),
                    labels: vec![],
                    tier: Some("default".to_string()),
                    pin: FoundPin {
                        version: Some("0.1.0".to_string()),
                        unknown: None,
                    },
                    unread: None,
                    scanned: Some(FoundScan { complete: true }),
                    advisories: vec![],
                    lookups: vec![],
                });
                dependencies.len() - 1
            }
        };
        let (releases, failed) = match answer {
            Ok(version) => (Some(vec![release("0.1.0"), release(version)]), None),
            Err(reason) => (None, Some(reason.to_string())),
        };
        let dependency = &mut dependencies[at];
        if failed.is_some() {
            dependency.scanned = Some(FoundScan { complete: false });
        }
        dependency.lookups.push(FoundLookup {
            lookup: lookup.to_string(),
            asked_at: began.to_string(),
            pin: Some("0.1.0".to_string()),
            notes_lookup: (*lookup == "github-releases").then(|| "github-release".to_string()),
            releases,
            failed,
        });
    }
    Recorded::Scanned(Findings {
        repository: REPOSITORY.to_string(),
        began: began.to_string(),
        commit: Some("32e2674f98df252875689f690f09a4d6694b289c".to_string()),
        uncommitted: false,
        headwater: "9c1786a960ddfa50f30e8739c1130313336b0c18".to_string(),
        tiers: vec![crate::held::TierFound {
            name: "default".to_string(),
            complete: true,
        }],
        dependencies,
    })
}

/// A person's word `word` on lodash's `version`, given at `at` by `by`.
pub fn acknowledged(version: &str, word: Word, by: &str, at: &str) -> Recorded {
    Recorded::Acknowledged(Acknowledgement {
        repository: REPOSITORY.to_string(),
        identity: "pkg:npm/lodash".to_string(),
        version: version.to_string(),
        word,
        by: by.to_string(),
        at: at.to_string(),
    })
}

/// `event`, a run's findings, as a run of `repository` records them.
fn of(repository: &str, event: Recorded) -> Recorded {
    let Recorded::Scanned(findings) = event else {
        panic!("not a run's findings: {event:?}")
    };
    Recorded::Scanned(Findings {
        repository: repository.to_string(),
        ..findings
    })
}

/// Each of `runs`, a repository, a version and when it was asked.
fn unread_runs(runs: &[(&str, &str, &str)]) -> std::collections::BTreeSet<UnreadRun> {
    runs.iter()
        .map(|(repository, version, asked_at)| UnreadRun {
            repository: repository.to_string(),
            version: version.to_string(),
            asked_at: asked_at.to_string(),
        })
        .collect()
}

/// The versions that a run could not read, over every repository of the
/// drive, whatever the order their events are recorded in, and each
/// repository's last answer beside them.
fn suite_of_unread_versions<S: Store>(fresh: impl Fn() -> S) {
    const SLUICE: &str = "pkg:github/boomdrivedev/sluice";
    let one = "0.98.0 is not offered: timber could not say whether 0.97.5 holds a breaking \
        change: the store did not answer. You can also read what changed and move the pin by hand";
    let several = one.replace("0.97.5 holds", "0.97.5, 0.97.6 and 0.98.0 hold");
    let sluice = |at: &str, answer| run(at, &[(SLUICE, "timber", answer)]);
    let unread = |store: &S| {
        store
            .unread_versions(SLUICE, "timber")
            .unwrap_or_else(|why| panic!("the read failed: {why}"))
    };

    // A store that holds nothing gives nothing.
    let store = fresh();
    assert_eq!(unread(&store), UnreadVersions::default());

    // Two repositories, the later run recorded first: the same in either
    // order.
    let nine = of(OTHER, sluice("2026-12-08T09:00:00Z", Err(one)));
    let ten = sluice("2026-12-08T10:00:00Z", Err(one));
    for events in [[&nine, &ten], [&ten, &nine]] {
        let store = fresh();
        for event in events {
            record(&store, event.repository(), event);
        }
        let runs = unread_runs(&[
            (OTHER, "0.97.5", "2026-12-08T09:00:00Z"),
            (REPOSITORY, "0.97.5", "2026-12-08T10:00:00Z"),
        ]);
        let answers = BTreeMap::new();
        assert_eq!(unread(&store), UnreadVersions { runs, answers });
    }

    // Several versions in one run, each at that run's time; an answer after
    // it, which stands beside them; a run that did not reach the lookup,
    // which gives no version; and another lookup's and another identity's,
    // which are neither.
    let store = fresh();
    let answered = sluice("2026-12-08T10:00:00Z", Ok("0.98.0"));
    let others = run(
        "2026-12-08T12:00:00Z",
        &[
            (SLUICE, "github-releases", Err(one)),
            ("pkg:github/boomdrivedev/flume", "timber", Err(one)),
        ],
    );
    for event in [
        &sluice("2026-12-08T09:00:00Z", Err(&several)),
        &answered,
        &sluice("2026-12-08T11:00:00Z", Err("nothing answers")),
        &others,
    ] {
        record(&store, REPOSITORY, event);
    }
    let given = unread(&store);
    assert_eq!(
        given.runs,
        unread_runs(&[
            (REPOSITORY, "0.97.5", "2026-12-08T09:00:00Z"),
            (REPOSITORY, "0.97.6", "2026-12-08T09:00:00Z"),
            (REPOSITORY, "0.98.0", "2026-12-08T09:00:00Z"),
        ])
    );
    let last = fold([&answered]).identities[SLUICE].lookups["timber"]
        .answer
        .clone();
    assert_eq!(given.answers.get(REPOSITORY), last.as_ref());
    assert_eq!(given.answers.len(), 1);
}

/// The held state the core's fold gives of `events`.
fn fold<'a>(events: impl IntoIterator<Item = &'a Recorded>) -> Held {
    let mut held = Held::default();
    for event in events {
        held.apply(event);
    }
    held
}

/// `event` recorded for `repository`: read, then recorded at the version
/// read, and again on `Moved`, until it is recorded.
fn record(store: &dyn Store, repository: &str, event: &Recorded) {
    loop {
        let (_, version) = store
            .read(repository)
            .unwrap_or_else(|why| panic!("the read failed: {why}"));
        match store.record(repository, version, event) {
            Ok(()) => return,
            Err(WriteError::Moved) => continue,
            Err(WriteError::Failed(why)) => panic!("the write failed: {why}"),
        }
    }
}

fn read(store: &dyn Store, repository: &str) -> (Held, Version) {
    store
        .read(repository)
        .unwrap_or_else(|why| panic!("the read failed: {why}"))
}

/// Every case of the seam, each against a fresh store `fresh` makes.
pub fn suite<S: Store + Sync>(fresh: impl Fn() -> S) {
    suite_of_unread_versions(&fresh);

    // An absent repository reads empty at version 0.
    let store = fresh();
    assert_eq!(read(&store, REPOSITORY), (Held::default(), Version(0)));

    // An event recorded at the version read is read back at the next
    // version, and another repository's events never move it.
    let store = fresh();
    let first = run(
        "2026-12-08T10:00:00Z",
        &[("pkg:npm/lodash", "npm", Ok("4.17.21"))],
    );
    store.record(REPOSITORY, Version(0), &first).unwrap();
    assert_eq!(read(&store, REPOSITORY), (fold([&first]), Version(1)));
    assert_eq!(read(&store, OTHER), (Held::default(), Version(0)));
    let Recorded::Scanned(findings) = &first else {
        unreachable!()
    };
    let other = Recorded::Scanned(Findings {
        repository: OTHER.to_string(),
        ..findings.clone()
    });
    assert!(matches!(
        store.record(OTHER, Version(0), &first),
        Err(WriteError::Failed(_))
    ));
    store.record(OTHER, Version(0), &other).unwrap();
    assert_eq!(read(&store, REPOSITORY), (fold([&first]), Version(1)));
    assert_eq!(read(&store, OTHER), (fold([&other]), Version(1)));

    // An event at a version no longer current is refused as moved, and
    // changes nothing (49).
    let second = run(
        "2026-12-08T11:00:00Z",
        &[("pkg:npm/lodash", "npm", Ok("4.17.22"))],
    );
    assert_eq!(
        store.record(REPOSITORY, Version(0), &second),
        Err(WriteError::Moved)
    );
    assert_eq!(read(&store, REPOSITORY), (fold([&first]), Version(1)));

    // Two runs at once, each reading and recording until it is recorded,
    // leave what both give, whichever recorded first (30, S8).
    let store = fresh();
    let early = run(
        "2026-12-08T10:00:00Z",
        &[
            ("pkg:npm/lodash", "npm", Ok("4.17.21")),
            (
                "pkg:github/boomdrivedev/sluice",
                "github-releases",
                Ok("0.22.0"),
            ),
        ],
    );
    let late = run(
        "2026-12-08T10:01:00Z",
        &[("pkg:npm/lodash", "npm", Ok("4.17.22"))],
    );
    let start = Barrier::new(2);
    std::thread::scope(|threads| {
        for event in [&early, &late] {
            let (store, start) = (&store, &start);
            threads.spawn(move || {
                start.wait();
                record(store, REPOSITORY, event);
            });
        }
    });
    assert_eq!(
        read(&store, REPOSITORY),
        (fold([&early, &late]), Version(2))
    );

    // The 10:01 run recorded before the 10:00 run: npm's 10:01 answer for
    // lodash and GitHub's 10:00 answer for sluice are kept.
    let store = fresh();
    record(&store, REPOSITORY, &late);
    record(&store, REPOSITORY, &early);
    let (held, _) = read(&store, REPOSITORY);
    assert_eq!(held, fold([&early, &late]));
    let lodash = held.identities["pkg:npm/lodash"].lookups["npm"]
        .answer
        .as_ref()
        .unwrap();
    assert_eq!(lodash.asked_at, "2026-12-08T10:01:00Z");
    let sluice = held.identities["pkg:github/boomdrivedev/sluice"].lookups["github-releases"]
        .answer
        .as_ref()
        .unwrap();
    assert_eq!(sluice.asked_at, "2026-12-08T10:00:00Z");

    // A run reads, a release of lodash is then dismissed, and the run
    // records: it is refused as moved, reads again and records, and the
    // dismissal stands.
    let store = fresh();
    let (_, version) = read(&store, REPOSITORY);
    let dismissal = acknowledged(
        "4.17.21",
        Word::Dismissed,
        "Ada <ada@example.com>",
        "2026-12-08T10:00:30Z",
    );
    store.record(REPOSITORY, version, &dismissal).unwrap();
    assert_eq!(
        store.record(REPOSITORY, version, &early),
        Err(WriteError::Moved)
    );
    record(&store, REPOSITORY, &early);
    let (held, version) = read(&store, REPOSITORY);
    assert_eq!((&held, version), (&fold([&dismissal, &early]), Version(2)));
    let Recorded::Acknowledged(given) = &dismissal else {
        unreachable!()
    };
    assert_eq!(held.acknowledgements, vec![given.clone()]);

    // A store that holds a repository's acknowledgements alone reads every
    // scan absent, every acknowledgement kept (29).
    let store = fresh();
    let withdrawal = acknowledged("4.17.21", Word::Withdrawn, "Grace", "2026-12-08T11:00:00Z");
    record(&store, REPOSITORY, &withdrawal);
    record(&store, REPOSITORY, &dismissal);
    let (held, version) = read(&store, REPOSITORY);
    assert!(held.identities.is_empty(), "{held:?}");
    assert_eq!(held.acknowledgements.len(), 2);
    assert_eq!(
        (held, version),
        (fold([&dismissal, &withdrawal]), Version(2))
    );

    // Each kind of event, recorded out of order, is read back as the
    // core's fold gives it: an answer later than a failure, a failure
    // later than the answer kept beside it, two answers of one time, two
    // scans of one time of which one is incomplete, and two
    // acknowledgements of one time.
    let store = fresh();
    let events = [
        run(
            "2026-12-08T12:00:00Z",
            &[("pkg:npm/lodash", "npm", Err("HTTP 502"))],
        ),
        run(
            "2026-12-08T09:00:00Z",
            &[
                ("pkg:npm/lodash", "npm", Ok("4.17.20")),
                ("pkg:npm/react", "npm", Err("HTTP 503")),
            ],
        ),
        run(
            "2026-12-08T11:00:00Z",
            &[
                ("pkg:npm/lodash", "npm", Ok("4.17.21")),
                ("pkg:npm/react", "npm", Ok("19.0.0")),
            ],
        ),
        run(
            "2026-12-08T11:00:00Z",
            &[
                ("pkg:npm/lodash", "npm", Ok("4.17.22")),
                ("pkg:npm/react", "npm", Err("HTTP 504")),
            ],
        ),
        acknowledged("4.17.22", Word::Skipped, "Grace", "2026-12-08T11:30:00Z"),
        acknowledged("4.17.22", Word::Dismissed, "Ada", "2026-12-08T11:30:00Z"),
    ];
    for event in &events {
        record(&store, REPOSITORY, event);
    }
    let (held, version) = read(&store, REPOSITORY);
    assert_eq!(
        (held, version),
        (fold(&events), Version(events.len() as u64))
    );
}
