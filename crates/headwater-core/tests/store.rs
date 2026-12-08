//! The store's seam suite, one function over any store, run against each
//! profile and the fake alike.

use std::collections::BTreeMap;
use std::sync::Barrier;

use headwater_core::held::{Asked, Held, Scan, Scanned};
use headwater_core::seams::{Listed, Listing};
use headwater_core::store::{Memory, Store, Version, WriteError};

fn release(version: &str) -> Listed {
    Listed {
        tag: format!("v{version}"),
        version: version.to_string(),
        date: None,
        link: format!("https://example.invalid/v{version}"),
        prerelease: None,
        withdrawn: false,
        notes: None,
        upstream_facts: BTreeMap::new(),
    }
}

/// A run that began at `began` and asked each lookup about its identity,
/// each listing `version`.
fn run(began: &str, asked: &[(&str, &str, &str)]) -> Scan {
    let mut scan = Scan {
        began: began.into(),
        identities: BTreeMap::new(),
    };
    for (identity, lookup, version) in asked {
        let scanned = scan
            .identities
            .entry(identity.to_string())
            .or_insert_with(|| Scanned {
                lookups: BTreeMap::new(),
                complete: true,
            });
        scanned.lookups.insert(
            lookup.to_string(),
            Asked {
                notes_lookup: None,
                listing: Listing::Listed(vec![release(version)]),
            },
        );
    }
    scan
}

/// `scan` recorded into the store: read, record, write at the version
/// read, and again on `Moved`, until the write is made.
fn record(store: &dyn Store, scan: &Scan) {
    loop {
        let (mut held, version) = store.read().unwrap();
        held.record(scan);
        match store.write(version, &held) {
            Ok(()) => return,
            Err(WriteError::Moved) => continue,
            Err(WriteError::Failed(why)) => panic!("the write failed: {why}"),
        }
    }
}

/// Every case of the seam, each against a fresh store `fresh` makes.
fn suite<S: Store + Sync>(fresh: impl Fn() -> S) {
    // An absent held state reads empty at version 0.
    let store = fresh();
    assert_eq!(store.read().unwrap(), (Held::default(), Version(0)));

    // A write at the version read is read back whole, at a later version.
    let store = fresh();
    let (mut held, version) = store.read().unwrap();
    held.record(&run(
        "2026-12-08T10:00:00Z",
        &[("pkg:npm/lodash", "npm", "4.17.21")],
    ));
    store.write(version, &held).unwrap();
    let (again, later) = store.read().unwrap();
    assert_eq!(again, held);
    assert!(later > version, "{later:?} after {version:?}");

    // A write at a version no longer current is refused as moved, and
    // changes nothing.
    let (_, current) = store.read().unwrap();
    let mut other = again.clone();
    other.record(&run(
        "2026-12-08T11:00:00Z",
        &[("pkg:npm/lodash", "npm", "4.17.22")],
    ));
    assert_eq!(store.write(version, &other), Err(WriteError::Moved));
    assert_eq!(store.read().unwrap(), (held, current));

    // Two runs at once, each reading, recording and writing until its
    // write is made, leave the held state both records give, whichever
    // wrote first: npm's 10:01 answer for lodash, and GitHub's 10:00
    // answer for sluice.
    let store = fresh();
    let early = run(
        "2026-12-08T10:00:00Z",
        &[
            ("pkg:npm/lodash", "npm", "4.17.21"),
            (
                "pkg:github/boomdrivedev/sluice",
                "github-releases",
                "0.22.0",
            ),
        ],
    );
    let late = run(
        "2026-12-08T10:01:00Z",
        &[("pkg:npm/lodash", "npm", "4.17.22")],
    );
    let start = Barrier::new(2);
    std::thread::scope(|threads| {
        for scan in [&early, &late] {
            let (store, start) = (&store, &start);
            threads.spawn(move || {
                start.wait();
                record(store, scan);
            });
        }
    });
    let mut both = Held::default();
    both.record(&early);
    both.record(&late);
    let (held, _) = store.read().unwrap();
    assert_eq!(held, both);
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
}

#[test]
fn b6_the_store_suite_holds_memory() {
    suite(Memory::default);
}
