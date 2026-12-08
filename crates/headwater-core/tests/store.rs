//! The store's seam suite, one function over any store, run against each
//! profile and the fake alike.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::Barrier;

use headwater_core::held::{Asked, Held, Scan, Scanned};
use headwater_core::seams::{Listed, Listing};
use headwater_core::store::{GitDirectory, Memory, Store, Version, WriteError};
use tempfile::TempDir;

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

/// `git` run in `dir`, with no hook, signature or settings of the host's.
fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=headwater",
            "-c",
            "user.email=headwater@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

/// A clone made for one case, and its store, which the clone outlives.
struct FreshClone {
    _dir: TempDir,
    store: GitDirectory,
}

impl FreshClone {
    fn new() -> FreshClone {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-q"]);
        FreshClone {
            store: GitDirectory::of(dir.path()),
            _dir: dir,
        }
    }
}

impl Store for FreshClone {
    fn place(&self) -> Option<String> {
        self.store.place()
    }
    fn read(&self) -> Result<(Held, Version), String> {
        self.store.read()
    }
    fn write(&self, read: Version, next: &Held) -> Result<(), WriteError> {
        self.store.write(read, next)
    }
}

#[test]
fn b6_the_store_suite_holds_the_git_directory() {
    suite(FreshClone::new);
}

/// A held state written in one worktree is read in a second of the same
/// clone, from the clone's common git directory, and neither worktree's
/// content holds it.
#[test]
fn c6_every_worktree_of_a_clone_reaches_one_held_state() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    std::fs::create_dir(&first).unwrap();
    git(&first, &["init", "-q"]);
    git(&first, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(&first, &["worktree", "add", "-q", second.to_str().unwrap()]);

    let one = GitDirectory::of(&first);
    let (mut held, version) = one.read().unwrap();
    held.record(&run(
        "2026-12-08T10:00:00Z",
        &[("pkg:npm/lodash", "npm", "4.17.21")],
    ));
    one.write(version, &held).unwrap();

    let other = GitDirectory::of(&second);
    assert_eq!(other.place(), one.place());
    assert_eq!(other.read().unwrap().0, held);
    let place = std::fs::canonicalize(other.place().unwrap()).unwrap();
    assert_eq!(
        place,
        std::fs::canonicalize(first.join(".git/headwater")).unwrap()
    );
    for worktree in [&first, &second] {
        let status = Command::new("git")
            .arg("-C")
            .arg(worktree)
            .args(["status", "--porcelain", "--ignored"])
            .output()
            .unwrap();
        assert!(status.stdout.is_empty(), "{worktree:?}");
    }
}

/// A held state that is not the held state's form, or is of another form's
/// number, reads as `Err` naming why, and no write is made over it.
#[test]
fn c6_a_held_state_that_does_not_read_says_why() {
    let clone = FreshClone::new();
    let folder = Path::new(&clone.place().unwrap()).to_path_buf();
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("held.json");
    for (text, said) in [
        ("not json", "not the held state's form"),
        (
            r#"{"format": 2, "version": 3, "identities": {}}"#,
            "of format 2, and this headwater reads format 1",
        ),
    ] {
        std::fs::write(&file, text).unwrap();
        let why = clone.read().unwrap_err();
        assert!(why.contains(said) && why.contains("held.json"), "{why}");
        for version in [Version(0), Version(3)] {
            assert!(matches!(
                clone.write(version, &Held::default()),
                Err(WriteError::Failed(_))
            ));
        }
        assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    }
}

/// A checkout in no git repository has no held state: it reads as `Err`
/// saying the checkout has no git directory, has no place, and takes no
/// write.
#[test]
fn c6_a_checkout_in_no_git_repository_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let store = GitDirectory::of(dir.path());
    assert_eq!(store.place(), None);
    assert_eq!(
        store.read(),
        Err("the checkout has no git directory".to_string())
    );
    assert_eq!(
        store.write(Version(0), &Held::default()),
        Err(WriteError::Failed(
            "the checkout has no git directory".to_string()
        ))
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}
