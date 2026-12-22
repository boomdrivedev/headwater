---
number: 8
title: The held state is headwater's store for the drive
status: proposed
date: 2026-12-10
supersedes: 6
decision-makers:
- the change headwater-remembers-what-it-has-seen's design
- its apply stage, which wrote it into `headwater-store`, `headwater_core::held` and `headwater_core::store`
---

# The held state is headwater's store for the drive

Status: proposed, until the user has seen it as a record. Where the held
state stands is the statement's (C.6, B.6), from the accepted decision
`headwater-keeps-its-held-state-as-its-store-for-each-drive`; the crate,
the drive, the repository's name, the events, the tables and the
opening are the change's design's own, made on the rules written, so
cheap to change. It supersedes record 0006.

## Context and problem statement

A run that asks only the tiers that are due (15) needs, between runs,
each release lookup's last answer for each identity with its time, and
each identity's newest scan and last complete scan. Record 0006 kept
them in one clone's git directory, so a scan on one host and a scan on
another each started over, nothing a person gave on a release was kept,
and no reader but a checkout of the clone saw what headwater found.

The statement now binds the held state to headwater's store for the
drive (C.6): every checkout of a repository, on every host of the drive,
reads and writes one held state (28, 50, 61), and a person's
acknowledgements are kept with it (A.5). The family opens a tool's
store through weir-resident
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`), with one
schema in the tool's repository from which weir's generator writes the
Rust (`each-stores-events-have-one-schema-and-one-generator`).

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The store is a crate of its own

`crates/headwater-store`, the moon project `store`, holds the generated
events, the versions spoken, the opening, the tables and their
materializers, `DriveStore` and `NotesFolder`. The core keeps the
`Store` and `Notes` seams, their fakes `Memory` and `MemoryNotes`, the
fold of events into the held state, and the seam suites, behind the
feature `suite`.

- Not taken: the store in the core. Every unit test of the logic would
  build tokio, LiveStore and SQLite.
- Not taken: the store in `crates/headwater`. The plugin's crate and the
  suite would reach it only through the binary.

### D2. The drive a command takes

`--drive`, else `HEADWATER_DRIVE`, else `local`, an empty value passed
over, checked as weir's `DriveId` before anything is read.
`headwater capture` reads its configuration's `drive` after `--drive`
and before the variable, since millpond hands an adapter its
configuration and its declared secrets alone. The store is
`stores/headwater_<drive>/` of `$XDG_STATE_HOME/headwater`, else
`~/.local/state/headwater`.

- Not taken: `BOOM_DRIVE`. Each tool names its own variable, as boom,
  timber and millpond do.

### D3. A repository is its origin's owner and name

The last two parts of the path of the clone's `origin` address, without
`.git`, lowercased: `git@github.com:BoomdriveDev/headwater.git`,
`https://github.com/boomdrivedev/headwater` and
`ssh://git@github.com/boomdrivedev/headwater.git` are each
`boomdrivedev/headwater`. git is asked with `--no-optional-locks`. A
checkout in no git repository, a clone with no `origin`, and an address
that names no owner and name have no held state, and the run says why.

- Not taken: the common git directory's path. It names nothing on
  another host.
- Not taken: GitHub's id. Only the cloud holds it.
- Not taken: the upstream of the current branch. A worktree's branch
  with no upstream would lose its held state.

### D4. The schema

`schema/v1/` in weir's form: `Scanned.schema.json` (`headwater.scan`),
`Acknowledged.schema.json` (`headwater.acknowledge`) and
`shared.schema.json`, each object closed. Every time headwater writes is
`date-time` in UTC to the second, which a `pattern` holds too, so its
times order as text; a release's date is upstream's spelling. No event
names its maker, and version 1 is spoken.

A dependency of `Scanned` gives its `labels`, every name its
declarations give it, and its `advisories` as a list, one entry for
each advisory lookup that answered of its pins. A release's upstream
facts are kept as each value's JSON text, since LiveStore's schema reads
no value of any type.

### D5. One event a scan, the releases at or after the pin, no notes

A run that scans at least one tier commits one `Scanned` event, and a
run that scans none commits nothing; its report says the held state was
not written, as no tier was due. Each answer gives the releases at or
after the pin it was asked at, the undecided ones among them, each with
its level against that pin; of an unknown pin, each lookup's newest
release alone. No event holds notes.

- Not taken: each lookup's whole listing. A dependency with thousands
  of versions would pass the sync's cap of 900,000 bytes on one message.
- Not taken: an event for each dependency. One event keeps a scan all
  or nothing.
- Not taken: an event for a run that scans no tier. It would add an
  event at every session's start that holds nothing.

### D6. The tables, the version and the fold

The materializers keep, by repository: `repositories` (the count of its
events, the version a read gives), `scans`, `answers`, `failures`,
`dependencies` (for a reader of the store) and `acknowledgements` (by
the event's sequence). Each upsert keeps the later of two by time and,
of two at one time, the greater by content, the content the JSON the
core gives of the answer or the failure, so the tables equal the core's
fold `Held::apply` of the same events in any order. A read keeps a
failure only while it is later than the answer. The seam suite records
each kind of event out of order and holds both the fake and the store's
profile to the fold.

`Store` is `read(repository) -> (Held, Version)` and
`record(repository, read, event)`, `Moved` where the repository's count
is no longer the version read, and a run reads and records again, to
eight tries. An event that names another repository is refused.

- Not taken: a row for each scan, folded on each read. A read would grow
  with every scan ever made.

### D7. A kept answer stands for a pin at or after its own

A kept answer stands for a dependency only where its pin is the
dependency's pin, or before it, and then gives the releases newer than
the pin now and those of undecided order. A dependency that holds a
kept answer, and none that stands for its pin, counts as never scanned.
An unknown pin takes only an answer of an unknown pin.

- Not taken: the answer of a later pin given anyway. The report would
  lack the releases between the two pins (8).
- Not taken: such a dependency reported as not yet looked for. It would
  stay so until the tier's cadence passed.

### D8. A command opens the store for one read or one write

`DriveStore` opens the store on a current-thread runtime for each read
and each write, and shuts it. An opening that finds the store held
tries again for up to `weir-bounded`'s `TRY_FOR`, 30 seconds, and then
says another process holds it, naming the store. A write to a store with
a backend waits up to 30 seconds for none of its events to wait on the
cloud before it shuts it; a read never waits for the cloud.

- Not taken: a serving process that leads headwater's stores. headwater
  writes one event a scan, and a resident can lead the store later with
  no change to its events.
- Not taken: the store held for the whole scan. A scan would keep every
  other scan out while its lookups answered.

### D9. The sync

The store syncs while the `host.toml` of an account in flume's
configuration folder, the first in the order of its folder's id whose file
reads and names the drive, lists `headwater` among the drive's `stores`,
with the host's key from weir-attach's key store, as timber's opening
does. Where none names the drive, where the file does not list the store,
and for `local`, the store has no backend.

### D10. The notes on the host

`NotesFolder` keeps each release's notes at
`notes/<SHA-256 of the identity>/<version>/<notes lookup>` of
`$XDG_DATA_HOME/headwater`, else `~/.local/share/headwater`, written
beside and renamed over. Where upstream wrote nothing, an empty mark
`<notes lookup>.wrote-nothing` stands beside it. A version or a lookup
spells its path part with each other byte as `%` and two hexadecimal
digits, so no part names a folder above. A report takes a release's
notes from this run's lookup where it asked, else from the folder, else
unread, saying this host keeps none, until the tier's next scan.

- Not taken: notes in the store. The decision keeps them out, and they
  run to tens of kibibytes a release.
- Not taken: asking a tier that is not due for its notes. A notes lookup
  answers in the release lookup's own answer, so it would reach the
  release lookups of a tier that is not due (15).

### D11. Acknowledgements in the core

`Held` keeps every acknowledgement, oldest first. The report decides
each release by its latest acknowledgement; leaves out a dismissed one;
leaves out a skipped one until a newer release that is not withdrawn is
listed, then holds it marked skipped; counts what each dependency's
acknowledgements leave out; and gives every acknowledgement of the
dependency. `headwater ack` records one `Acknowledged` at the version
read.

### D12. The git directory profile goes

`GitDirectory` and its tests go. `<git common dir>/headwater/` is read
by nothing and left as it is. The report's held state keeps `place`,
now the store's id, beside the `drive`, the `store` and the
`repository`, so its form only gains fields (35).

### Consequences

- Good: every checkout of a repository, on every host of the drive,
  reads one held state, and a person's word on a release holds for all
  of them.
- Good: a reader of the store sees every dependency, its pin and what is
  newer, without notes.
- Bad: a second host gives a release's notes unread until its tier's
  next scan reads them.
- Bad: each read or write opens the store again, and a write to a drive
  whose cloud does not answer takes 30 seconds longer.
- Bad: LiveStore's Rust client builds with Rust 1.99.1 at least, so the
  tree pins 1.99.1, and bindgen builds SQLite's bindings at each build.
- A repository moved on GitHub keeps its held state under the name it
  was written with, and its first scans under the new name ask every
  tier.
