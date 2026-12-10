## Context

A scan reads the repository state once, reads the held state through the
core's `Store` seam (`crates/headwater-core/src/store.rs`), asks the due
tiers' release lookups and every known pin's advisory lookup, records
what they answered into the held state with `Held::record`
(`held.rs`), writes it whole at the version read, and derives the report
from the answers held (`report.rs`). The one profile of the seam,
`GitDirectory`, keeps `held.json` in the clone's common git directory,
each lookup's whole listing in it with its notes (record 0006). Nothing
gives or keeps an acknowledgement. `headwater scan` and
`headwater capture` (`crates/headwater/src/main.rs`) both scan through
`headwater::scan::scan`.

The statement now binds the store to headwater's store for the drive
(C.6), from the accepted decision
`headwater-keeps-its-held-state-as-its-store-for-each-drive`. The family
opens a tool's store through `weir-resident`
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`), with one
schema in the tool's repository from which weir's generator writes the
Rust (`each-stores-events-have-one-schema-and-one-generator`), and
LiveStore's Rust crates at the source and revision weir names
(`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).
timber's drive profile (`crates/timber/src/profiles/ledger/drive/` in
boomdrivedev/timber) is the nearest working example: its opening, its
accounts and `host.toml`, its spoken versions and its generated events.
headwater's gate runs `check-static` alone and no cargo build (record
0004).

See proposal.md for why; the requirements are this change's specs.

## Goals / Non-Goals

**Goals:**

- The core stays the one place that decides what is due, what a report
  holds and what an acknowledgement leaves out (33); the store keeps and
  gives back events and nothing else.
- One seam suite holds the store's profile and its fake alike
  (`a-fake-is-proved-by-its-seams-suite-alone`).
- Unit tests of the logic start no store and no runtime
  (`logic-is-tested-as-units-and-few-tests-run-the-binary`).

**Non-Goals:**

- Fewer advisory requests, or keeping an advisory lookup's answer
  between runs: every scan still asks about every known pin (59).
- A serving process, an import of `held.json`, and a page of the store.

## Decisions

### D1. The store is a crate of its own

`crates/headwater-store`, moon project `store`, holds the generated
events (`src/events/`), `SPOKEN` and `MAKERS`, the opening, the tables
and their materializers, `DriveStore`, the store's profile of the core's
`Store` seam, and `NotesFolder`, the host's notes. The core keeps the
seam, its fake `Memory`, the fold of events into the held state, and
the seam suite, which it gives behind a feature `suite` that
`headwater-store`'s dev-dependency turns on. `crates/headwater` wires
`DriveStore` and `NotesFolder` into `scan`, `capture` and `ack`.

- Not taken: the store in the core. Every unit test of the logic would
  build tokio, LiveStore and SQLite.
- Not taken: the store in `crates/headwater`. The plugin's crate and the
  suite would reach it only through the binary.

### D2. The drive a command takes

`--drive`, else `HEADWATER_DRIVE`, else `local`, an empty value passed
over, checked as weir's `DriveId` before anything is read. `capture`
reads the configuration's `drive` after `--drive` and before the
variable, since millpond hands an adapter `CAPTURE_CONFIG` and its
declared secrets alone.

- Not taken: `BOOM_DRIVE`. Each tool names its own variable, as boom,
  timber and millpond do.

### D3. A repository is its origin's owner and name

The repository is the owner and name in the address of the clone's
`origin` remote, the last two parts of its path without `.git`,
lowercased: `git@github.com:BoomdriveDev/headwater.git`,
`https://github.com/boomdrivedev/headwater` and
`ssh://git@github.com/boomdrivedev/headwater.git` are all
`boomdrivedev/headwater`. git is asked with `--no-optional-locks`, so
it writes nothing. A checkout in no git repository, or whose clone
names no `origin`, has no held state, and the run reads it as unread
with why. flume, sluice and timber name a repository the same way, from
the address of the runner's copy
(`the-cloud-follows-a-moved-repository-by-githubs-id-and-tells-each-host`).

- Not taken: the common git directory's path. It names nothing on
  another host.
- Not taken: GitHub's id. Only the cloud holds it.
- Not taken: the current branch's upstream remote. A worktree's branch
  with no upstream would lose its held state.

### D4. The schema

`schema/v1/` in weir's form: `Scanned.schema.json` (`x-permission`
`headwater.scan`), `Acknowledged.schema.json` (`headwater.acknowledge`)
and `shared.schema.json`, each closed (`additionalProperties: false`).
Every time is `date-time` in UTC to the second, `2026-12-10T09:00:00Z`,
which a `pattern` holds as well, so every time headwater writes orders
as text. No event names its maker (`MAKERS` is empty): `by` names a
person as the request gave it, not the store's principal. `SPOKEN` lists
version 1.

A `Scanned` event:

```json
{
  "repository": "boomdrivedev/headwater",
  "began": "2026-12-10T09:00:00Z",
  "commit": "32e2674f98df252875689f690f09a4d6694b289c",
  "uncommitted": false,
  "headwater": "0.4.0",
  "tiers": [{ "name": "favorites", "complete": true }],
  "dependencies": [
    {
      "identity": "pkg:npm/lodash",
      "labels": [],
      "tier": "favorites",
      "pin": { "version": "4.17.20" },
      "unread": null,
      "scanned": { "complete": true },
      "advisories": [{ "lookup": "osv", "named": [], "unread": null }],
      "lookups": [
        {
          "lookup": "npm",
          "asked_at": "2026-12-10T09:00:00Z",
          "pin": "4.17.20",
          "notes_lookup": null,
          "releases": [
            { "version": "4.17.20", "tag": "4.17.20", "date": "2020-08-13T17:00:00Z", "link": "https://www.npmjs.com/package/lodash/v/4.17.20", "prerelease": false, "withdrawn": false, "upstream_facts": {} },
            { "version": "4.17.21", "tag": "4.17.21", "date": "2021-02-20T15:42:00Z", "link": "https://www.npmjs.com/package/lodash/v/4.17.21", "prerelease": false, "withdrawn": false, "level": "patch", "upstream_facts": {} }
          ]
        },
        { "lookup": "deps-dev", "asked_at": "2026-12-10T09:00:00Z", "pin": "4.17.20", "failed": "HTTP 502" }
      ]
    }
  ]
}
```

Each dependency of the repository state is in the event, with its pin
and advisories, so a reader of the store sees every dependency and not
only those with a newer release. `labels` holds every name its
declarations give it, and `advisories` one entry for each advisory lookup
that answered of its pins. `scanned` is null, and `lookups` empty, for a
dependency whose release lookups this run did not ask. A pin is
`{"version": …}` or `{"unknown": <why>}`; an unknown pin's answer gives
each lookup's newest release alone. A release's `level` is against the
answer's `pin`, and absent for the pin's own release and of an unknown
pin. A release's upstream facts are kept as each value's JSON text,
since LiveStore's schema reads no value of any type.

An `Acknowledged` event:

```json
{
  "repository": "boomdrivedev/headwater",
  "identity": "pkg:npm/lodash",
  "version": "4.17.21",
  "word": "dismissed",
  "by": "Ada <ada@example.com>",
  "at": "2026-12-10T09:05:00Z"
}
```

`word` is `dismissed`, `skipped` or `withdrawn`.

### D5. One event a scan, releases at or after the pin, no notes

A run that scans at least one tier commits one `Scanned` event; a run
that scans none commits nothing. Each answer gives the releases at or
after the pin it was asked at, the undecided ones among them, and never
notes. The event is what the accepted decision names: the repository,
the tiers covered and, for each dependency, its identity, its pin, the
releases newer than the pin with their levels, its advisories, or that
it is unread. The pin's own release is kept for its withdrawn mark (8).

- Not taken: each lookup's whole listing. A dependency with thousands
  of versions would pass the sync's cap of 900,000 bytes on one
  message, and a reader of the store wants the releases newer than the
  pin.
- Not taken: an event for each dependency. The decision gives one event
  a scan, and one event is all or nothing with no commit of many.
- Not taken: an event for a run that scans no tier. It would add one
  event at every session's start, holding nothing a tier's scan does not.

### D6. The tables, the version and the fold

The materializers keep, by repository:

| table | key | holds |
|---|---|---|
| `repositories` | repository | `events`, the count of its events: the version a read gives (48) |
| `scans` | repository, identity | the newest scan's start and whether it was complete, and the last complete scan's start |
| `answers` | repository, identity, lookup | the later answer: its time, its pin, its notes lookup, its releases as JSON |
| `failures` | repository, identity, lookup | the later failure: its time and reason |
| `dependencies` | repository, identity | the newest scan's label, tier, pin, unread and advisories, for a reader of the store |
| `acknowledgements` | the event's sequence | every acknowledgement, as given |

Each upsert keeps the later of two by time and, of two at one time, the
greater by content, as `Held::record` keeps them today, so two scans
recorded in either order give one held state (30). Times compare as
text, which D4's form makes the order of time. A read selects the
repository's rows into `Held`; the fake folds the same events through
the core's `Held::apply`. The seam suite plays each scenario of the
held-state spec over both.

`Store` becomes `read(repository) -> (Held, Version)` and
`record(repository, read: Version, event) -> Result<(), WriteError>`,
`Moved` where the repository's count is no longer `read`; the scan reads
and records again, to eight tries, as today.

- Not taken: a row for each scan, folded on each read. A read would grow
  with every scan ever made.

### D7. A kept answer stands for a pin at or after its own

`Held::answers` gives a dependency each kept answer whose pin is the
dependency's pin, or before it by the version order, with the releases
newer than the dependency's pin now and those whose order against it is
undecided. `held::tiers` counts a dependency that holds a kept answer,
and none that stands for its pin, as never scanned, so its tier is due.
A pin that is unknown now takes no kept answer of a known pin, and a
known pin none of an unknown one.

- Not taken: give the answer of a later pin anyway. The report would
  lack the releases between the two pins (8).
- Not taken: report such a dependency as not yet looked for. It would
  stay so until the tier's cadence passed.

### D8. A command opens the store for one read or one write

`DriveStore` builds a current-thread tokio runtime for each `read` and
each `record`, opens the store through `weir_resident::store::open`,
reads or commits, and shuts it, so a scan holds the store for neither
its lookups nor its derivation. An opening that finds the store held
tries again for up to `weir-bounded`'s `TRY_FOR`, 30 seconds, and then
answers that another process holds it, naming the store. Where the store
has a backend, `record` waits up to 30 seconds for no event to wait on
the cloud, read from the store's sync health, before it shuts it; a read
never waits for the cloud. millpond's commands open its store the same
way (`a-millpond-command-opens-its-store-only-to-read-or-write-it`).

- Not taken: a serving process that leads headwater's stores, as boom
  host and timber's keeper do. headwater writes one event a scan, and a
  resident can lead the store later with no change to its events.
- Not taken: the store held for the whole scan. A scan would keep every
  other scan out while its lookups answered.

### D9. The sync

The store syncs while the `host.toml` of an account in flume's
configuration folder names the drive, the first account in id order
whose file reads and names it, with the host's key from weir-attach's
key store, as timber's opening does (`open.rs`'s `Accounts`). Where no
file names the drive, and for `local`, the store opens with no backend.

### D10. The notes on the host

`NotesFolder` keeps notes in `notes/` of headwater's data folder,
`$XDG_DATA_HOME/headwater`, else `~/.local/share/headwater`: one file
for each identity, version and notes lookup, at
`notes/<SHA-256 of the identity>/<version>/<notes lookup>`, holding the
notes whole, or empty with a mark where upstream wrote nothing; each
written beside and renamed over. A scan keeps each release's notes its
lookups read. A report's releases from a kept answer take their notes
from the folder; a release this host keeps no notes of has them unread,
saying so, until its tier's next scan (55). The core reads notes through
a seam with a fake in memory.

- Not taken: notes in the store. The decision keeps them out, and they
  run to tens of kibibytes a release.
- Not taken: ask a tier that is not due for its notes. A notes lookup
  answers in the release lookup's own answer, so it would reach release
  lookups of a tier that is not due (15).

### D11. Acknowledgements in the core

`Held` keeps each acknowledgement. `report::derive` decides each release
by its latest acknowledgement, by `at` and of two at one time by
content; leaves out a dismissed release; leaves out a skipped one until
a release newer than it and not withdrawn is listed, then holds it
marked `skipped`; counts, for each dependency, what its acknowledgements
leave out; and gives every acknowledgement of the dependency, oldest
first. `Options` gains `disregard_acknowledgements`. The report's form
gains `acknowledgements`, `left_out_by_acknowledgements` and a release's
`skipped`, and loses nothing (35). Advisories never read an
acknowledgement (22).

`headwater ack` reads the repository state to find the dependency and
its version rules, spells the version in their normal spelling, names
`--by` or git's `user.name <user.email>`, reads the held state and
records one `Acknowledged` at the version read.

### D12. The git directory profile goes

`GitDirectory` and its tests go. `<git common dir>/headwater/` is read
by nothing and left as it is. Record 0006 is superseded by a new record.

### D13. weir and LiveStore

Every weir crate headwater takes moves to one revision of weir's main
that holds `weir-resident`'s opening, its commit check and its sync
health, and LiveStore's crates come at the source and revision weir's
`Cargo.toml` names there. LiveStore's crates build SQLite's bindings
with bindgen, so `devenv.nix` takes `pkgs.rustPlatform.bindgenHook` on
each system and the flake's package on Linux, as timber's do
(`timbers-shell-takes-bindgens-libclang-from-nixpkgs-on-each-system`).

### D14. The check of the generated Rust

`crates/headwater-store/examples/schema-generated.rs` compares the
committed `src/events/` with what `weir_schema::check` writes from
`schema/`, in memory, naming each file that differs, is missing or
names no version. The task `store:schema-generated` runs it, tagged
`check-fast` alone, and `store:test` runs the same check as a unit test.

- Not taken: tag it `check-static`, as timber does. Running the example
  builds it, and headwater's gate runs no cargo build (record 0004).

### D15. Where the decisions are kept

Record 0008 in `docs/adr/`, proposed until the user's yes, gives D1 to
D12 and supersedes record 0006. Each decision that binds beyond its
code is proposed to Boom with this design as its provenance: D2, D3, D5,
D7 and D8. headwater's store gets its narrative in Boom, which lists its
events (`a-stores-narrative-draws-its-newest-schema-version`).

## Risks / Trade-offs

- [A large stale repository's `Scanned` event passes the sync's cap] →
  the commit is refused whole, the report says the held state was not
  written with the size and the cap, and the next scan asks again; a
  later schema version can split a scan.
- [The cloud does not yet speak headwater's version 1] → the drive
  `local` works on the host; a synced drive's events wait on the host's
  copy, and its sync health shows the cloud's refusal, until
  boomdrive-cloud pins headwater's schema.
- [Each scan adds an event, and LiveStore keeps them] → a scan writes
  only when a tier was due, so a repository adds at most one event a
  cadence per checkout scanning it; compaction is the family's own.
- [millpond hands the adapter no `HOME` or XDG folder] → the state or
  data folder cannot be found, the held state is unread with why, and
  the run still captures every release.
- [Every reader trusts the text order of times] → every writer is
  headwater, D4's pattern refuses any other spelling, and the suite has
  a scenario of two times out of order.
- [A moved repository's held state stays under its old name] → its
  first scans under the new name ask every tier, and acknowledgements
  given before the move do not apply until a later change reads the
  earlier names `host.toml` gives.

## Migration Plan

Nothing is carried over (29). The first scan of each repository after
an upgrade finds every tier due and writes the drive's store; a person
may delete `<git common dir>/headwater/`. Going back to a release before
this one reads the git directory again, and the store is left as it is.
