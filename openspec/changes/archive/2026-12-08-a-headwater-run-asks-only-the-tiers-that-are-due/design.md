## Context

A run reads the repository state once (`headwater_core::read_repository`),
asks every dependency's release lookups and every known pin's advisory
lookups in `headwater::scan`, and derives the report in
`headwater_core::report::derive`, which reaches no lookup (32, 33).
Nothing is kept between runs. A tier's cadence is read as a string from
`.config/headwater.toml` and given in the report, and nothing reads its
length. `headwater scan` and `headwater capture` both call
`headwater::scan::scan`.

The statement fixes the store: the files under `<git common dir>/headwater/`,
written beside the old and renamed over it under a lock (C.6, B.6), kept
by identity, release and lookup and never by repository state (63).

The Boom rule `every-tools-records-for-a-drive-are-its-livestore-store`
binds the whole system: each record a tool keeps for a drive is an event
of its LiveStore store, and a design that keeps a tool's records anywhere
else names the rule and says why. This design keeps the held state in
the clone's git directory, as C.6 says, for these reasons. It is kept for
one clone of one repository, never for a drive: a host with no drive
runs headwater on its own (C.8). Everything in it can be discarded (29),
so it is a record of nobody's: it is what the lookups last answered,
kept so a run need not ask again within a cadence. headwater's records
for a drive are its captures, which reach millpond's store through
millpond (narrative `how-a-set-release-reaches-each-host`). The
acknowledgements, the one part that cannot be discarded, are out of this
change; where they are kept is decided with them.

See proposal.md for why; the requirements are the specs of this change.

## Goals / Non-Goals

**Goals:**

- A run that finds no tier due reaches no release lookup.
- One pure function of the core says which tiers are due, from the
  reading, the held state and the time asked, so no surface computes a
  due tier of its own (33).
- The store is a seam with one suite, run against its git directory
  profile and its fake.

**Non-Goals:**

- Fewer advisory requests: every run asks about every known pin (59).
- Sharing a held state between clones on several hosts.
- Keeping an advisory lookup's answer between runs.

## Decisions

### D1. The held state is one JSON file

`<git common dir>/headwater/held.json`:

```json
{
  "format": 1,
  "version": 12,
  "identities": {
    "pkg:npm/lodash": {
      "scans": {
        "newest": { "began": "2026-12-08T09:00:00Z", "complete": false },
        "last_complete": "2026-12-07T09:00:00Z"
      },
      "lookups": {
        "npm": {
          "answer": {
            "asked_at": "2026-12-07T09:00:00Z",
            "notes_lookup": null,
            "releases": [{ "tag": "4.17.21", "version": "4.17.21", "...": "the lookup's Listed, whole" }]
          },
          "failed": { "asked_at": "2026-12-08T09:00:00Z", "reason": "HTTP 502" }
        }
      }
    }
  }
}
```

`format` is the form's own number: a headwater that meets one it does
not know reads the held state as unread and writes nothing over it.
`version` counts the writes and is the version read and written (48,
49). An identity's `answer` is the lookup's last listing, notes whole as
the lookup read them (C.6), with the time it was asked; `failed` is kept
only while it is later than `answer`. `scans` is the identity's newest
scan, when it began and whether it was complete, and when its last
complete scan began. Every time is RFC 3339 in UTC, compared as a time
and never as text.

Two other forms were weighed. A file per identity writes less, but a
write of many files is not all or nothing without a manifest of its
own (49). SQLite makes it all or nothing by itself, at the price of a
native library in a static binary for a file read and written once a
run.

### D2. The store is a seam with a fake

`headwater_core::store`:

```rust
pub struct Version(pub u64);
pub enum WriteError { Moved, Failed(String) }
pub trait Store {
    /// Where the held state is kept, as a report names it.
    fn place(&self) -> Option<String>;
    /// The held state and the version it was read at; an absent one is
    /// empty at version 0; one that cannot be read is Err with why.
    fn read(&self) -> Result<(Held, Version), String>;
    /// `next` whole, only where the held state is still at `read`.
    fn write(&self, read: Version, next: &Held) -> Result<(), WriteError>;
}
```

`GitDirectory::of(checkout)` asks
`git --no-optional-locks -C <checkout> rev-parse --path-format=absolute --git-common-dir`.
Where git names none, `read` is Err with "the checkout has no git
directory", `write` fails, and `place` is none. Its `write` makes
`headwater/`, opens `headwater/lock` and holds `std::fs::File::lock` on
it (stable since Rust 1.89; the tree pins 1.98.1) while it reads the
version on disk, refuses with `Moved` where it differs from `read`,
writes `held.json.<pid>.tmp`, syncs it, and renames it over `held.json`.
`read` takes no lock, since a rename is seen whole or not at all. The
lock is released when its file is closed, so a run that dies leaves no
stale lock; a lock file made with `create_new` would. `Memory` is the
fake: a mutex over the held state and its version, for the core's and
the command line's unit tests. One seam suite, `tests/store.rs`, runs
every case against both (`a-fake-is-proved-by-its-seams-suite-alone`);
what C.6 alone says, the worktrees sharing one held state and a file
that does not read, are the git directory's own cases there.

### D3. A run's record, merged so the later answer wins

`headwater_core::held::Scan` is what one run learned: when it began (the
options' `asked_at`), and for each identity it asked, each release
lookup's answer and whether its scan was complete. An identity's scan is
complete where every release lookup and every advisory lookup asked
about it answered (vocabulary: complete). Each dependency of a scanned
tier gets a record, one asked of no release lookup among them, complete
(58), so a tier of container images alone is not unscanned for ever.

`Held::record(&mut self, scan: &Scan)` keeps, for each identity and
lookup, a listing as `answer` where it is later than the one held, and a
failure as `failed` where it is later than both; the newest scan where
it began later; and the last complete scan where it is complete and
began later. Since each field keeps the later of two, recording two runs
in either order gives one held state, which is what makes two runs at
once as if one ran after the other (30). So the run's write is a loop:
read, record, write at the version read, and on `Moved` read again and
record again, to eight tries, after which the report says the held state
kept moving and was not written. Holding the lock for the whole run was
the other way, and it would make a second run wait on the first's
lookups.

### D4. When a tier is due, by identity

`headwater_core::held::tiers(reading, held, at) -> BTreeMap<String, TierScans>`,

```rust
pub struct TierScans {
    pub newest: Option<String>,        // the latest of its dependencies' newest scans
    pub last_complete: Option<String>, // the earliest of their last complete scans
    pub due: bool,
    pub due_at: Option<String>,        // last_complete + cadence, where not due
}
```

A tier is due where one of its dependencies has no scan held, where one's
newest scan was incomplete, where `at` is at or past `last_complete` plus
the cadence, or where it names a dependency another tier names alike
(57). A tier is a name and a membership the repository state gives, and
63 keeps the held state by identity, so due is derived from the
identities' scans each time it is asked; two checkouts whose tiers
differ share every answer and each finds its own tiers due. Keeping a
scan time by tier name was the other way: a tier renamed or redefined in
another checkout would carry a time over dependencies it never read. A
dependency a tier gains has no scan held, so the tier is due, as the
vocabulary's "never scanned" reads.

### D5. What a run asks

`headwater::scan::report(reading, lookups, store, options)`:

1. reads the store; where it is unread, every tier is due and nothing
   will be written;
2. finds the due tiers at `options.asked_at` (D4);
3. asks the release lookups of the dependencies placed in a due tier and
   of those two tiers name alike, probing a package manager only where
   one of them wants it;
4. asks the advisory lookups about every known pin, as now (59);
5. records the run (D3) and writes it, unless the read failed;
6. gives the derivation, for every dependency, the answers of the
   recorded held state for the lookups the binding binds
   (`Held::answers`), so a dependency of a tier not asked reads its held
   answers and one just asked its new ones.

`Answered` gains `asked_at: String` and `held: Option<HeldAnswer>`, the
last listing and its time where `listing` is a failure. `derive` reads
the releases from `listing`, else from `held` (64). `scan` takes the
store too, and `main.rs` passes `GitDirectory::of(repo)` to the scan and
to the capture alike, so the capture's run asks only the due tiers and
still offers every newer release.

### D6. The report's new fields

The form only gains fields (35):

```json
"held": { "place": "/src/acme/.git/headwater", "read": true, "written": false, "reason": "Permission denied (os error 13)" },
"tiers": [{
  "name": "favorites", "cadence": "1d", "prereleases": false,
  "asked": false,
  "newest_scan": "2026-12-08T09:00:00Z",
  "last_complete_scan": "2026-12-08T09:00:00Z",
  "due": false,
  "due_at": "2026-12-09T09:00:00Z",
  "dependencies": [{
    "lookups": [{
      "lookup": "npm", "answer": "unreached", "reason": "HTTP 502",
      "asked_at": "2026-12-08T09:00:00Z",
      "held": { "asked_at": "2026-12-07T09:00:00Z", "releases": 3 }
    }]
  }]
}]
```

`reason` is given where the held state was not read or not written.
`asked` says whether this run asked the tier's release lookups; `due` and
`due_at` are as of the report's `asked_at`, after the run's answers are
recorded, so a tier scanned completely is not due and one left
incomplete is.

### D7. A cadence's spelling

A cadence is `^[1-9][0-9]*[hdw]$`, read in `Config::parse` into a
`time::Duration`, `Config::cadence_length(tier)` beside
`Config::cadence(tier)`, which keeps the spelling the report gives.
Anything else refuses the file, naming the tier and saying the cadence
is not a whole number of hours, days or weeks. Hours are the finest
spelling: a source's releases change over days, and a finer one is cheap
to add. ISO 8601's `P1D` was the other way, unlike the `7d` that C.7,
the site and every tiers declaration already spell.

### D8. The tiers declaration's refusals are one table

`crates/headwater-core/tests/tiers_declaration.rs` reads each file under
`crates/headwater-core/tests/cases/tiers-declaration/`, one for each kind
of refusal and one accepted (does-not-parse, unknown-key,
tier-named-default, identity-with-version, misnamed-binding,
cadence-in-words, accepted), and compares `Config::parse`'s answer with
the file beside it, `<case>.answer`
(`wrong-input-is-one-table-of-cases-for-each-input`). It replaces the
unit tests `sixty_seven_a_misspelt_binding_is_refused` and
`a_file_that_names_no_package_url_is_refused`. Its files are excluded
from treefmt by name, since one case is on purpose not TOML and taplo
would refuse it (`each-tracked-file-has-a-formatter`).

### D9. Two rules over every input are property tests

The due rule (D4) and the merge (D3) hold for every input, so each is one
`proptest` test that generates the inputs
(`a-rule-over-every-input-is-one-property-test`): any cadence, last
complete scan and time asked, the tier due exactly when the time is at
or past the scan plus the cadence; and any two runs' records, recorded
in either order, giving one held state holding the later answer of
each. `proptest` 1 joins the workspace's dependencies and the core's
dev-dependencies.

### D10. The text for a person

The tier line gains its scans: `tier favorites (cadence 1d): not asked,
newest scan 2026-12-08T09:00:00Z, due at 2026-12-09T09:00:00Z`, or
`asked, newest scan …, due` where it is due, or `never scanned` where it
has none. A lookup that failed beside an answer held gives, under its
dependency, `npm unreached: HTTP 502; its releases are npm's answer of
2026-12-07T09:00:00Z`. Where the held state was not read or not
written, the text's head says `held state not read: <reason>` or `held
state not written: <reason>`.

## Risks / Trade-offs

- [`held.json` holds every listing with its notes whole, and a run
  rewrites it whole] → a repository with many dependencies writes a
  file of some megabytes a run; splitting it by identity under a
  manifest is a change of the store's profile alone, behind the seam.
- [Two checkouts that declare one identity with different tag schemes
  share one answer for it] → the later answer wins (30), and the next
  scan of either checkout's tier asks again; the answer's identity is
  what 63 keys by.
- [A cadence spelt otherwise was accepted until now] → the report names
  the file unread with the reason, and the checkout is read as if no
  file stood; the fix is one word in the file.
- [A dependency whose tier is not due gives a release found a cadence
  ago] → its lookup's `asked_at` and the tier's `newest_scan` say how
  old the answer is; a scan that must be fresh deletes the held state
  (29) until the named-tier scan lands.
- [`proptest` adds crates to `Cargo.lock`, and the gate's sandbox holds
  no network] → the core's type check in the devenv shell fetches them
  into the host's Cargo cache, as `ureq`'s were.

## Migration Plan

The first run after this change finds no held state, scans every tier
and writes it. Rollback is reverting the change's commits; the file
under `<git common dir>/headwater/` is then read by nothing and can be
deleted.
