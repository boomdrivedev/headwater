# drive-store Specification

## Purpose
headwater's store for each drive (C.6): where its held state is kept as
events, made with weir as every tool's store is, on one host with no
cloud and synced through the cloud with one, and how a command reaches
it.

## Requirements

### Requirement: headwater's store has one schema in its repository

headwater's store SHALL have one schema, `schema/v1/` of headwater's
repository in weir's form: one file for each event, `Scanned` and
`Acknowledged`, naming `headwater.scan` and `headwater.acknowledge` in
`x-permission`, and one `shared.schema.json` of the definitions they
share
(`a-stores-schema-holds-one-file-for-each-event-with-its-permission`).
Each format SHALL be `date-time`, and each integer SHALL give a maximum
of at most 2^53 − 1 (`a-stores-schema-gives-only-limits-both-ends-check`).

#### Scenario: The schema's folder

- **WHEN** `schema/v1/` is listed
- **THEN** it holds `Scanned.schema.json`, `Acknowledged.schema.json` and `shared.schema.json`, and weir's generator reads it with no refusal

### Requirement: The committed Rust is what weir writes from the schema

The Rust of headwater's events SHALL be what weir's generator writes
from `schema/v1/`, and a check SHALL fail, naming each file, where the
committed Rust differs from it, is missing or names no version, writing
nothing in the tree (`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/Acknowledged.schema.json` and the generated Rust is left as it was
- **THEN** the check fails naming the generated file that differs

### Requirement: The store opens as the cloud speaks it

headwater SHALL open each store with the names of the events it lists as
spoken and the generated check, so a commit of an event not listed, or
that fails its check, is refused whole on the host before the store
takes it (`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`).
Each listed event SHALL be one the schema holds.

#### Scenario: An event its check refuses

- **WHEN** an `Acknowledged` event whose word is `forgotten` is committed
- **THEN** the commit is refused naming the event and the reason, and the store holds none of the commit's events

#### Scenario: The spoken versions

- **WHEN** the events headwater lists as spoken are read beside the events of the generated Rust
- **THEN** they are `v1.Scanned` and `v1.Acknowledged`, and each is one of them

### Requirement: A command's drive is the one it names, else local

A command SHALL take its drive from `--drive`, else `HEADWATER_DRIVE`,
else `local`, an empty value passed over. A drive that is not of a
drive's form, letters, digits, `-` and `_`, SHALL refuse the command
naming it before anything is read or asked.

#### Scenario: No drive named

- **WHEN** `headwater scan` runs with no `--drive` and no `HEADWATER_DRIVE`
- **THEN** its held state is read from and written to the store `headwater_local`

#### Scenario: A drive of no drive's form

- **WHEN** `headwater scan --drive 'a b'` runs
- **THEN** it is refused naming the drive, no lookup is reached and no store is opened

### Requirement: A drive's store is a folder of headwater's state

The store of a drive SHALL be named `headwater_` and the drive's id, and
kept in `stores/headwater_<drive>/` of headwater's state folder,
`$XDG_STATE_HOME/headwater`, else `~/.local/state/headwater`
(`a-store-of-a-drive-is-named-by-its-store-and-its-drive`,
`a-tool-opens-its-store-for-a-drive-through-weir-resident`). The store
SHALL keep its events across an opening.

#### Scenario: A store opened again

- **WHEN** a scan writes its findings to the store of `local`, and a later scan opens it
- **THEN** the store is the folder `stores/headwater_local/` of headwater's state folder, and the later scan reads the findings

### Requirement: A store's tables name the build that filled them

The tables of a store SHALL name the build of headwater that filled
them, and a store that another build filled SHALL have its tables built
again from its events before any read
(`every-copy-of-a-stores-tables-names-the-build-that-filled-them`).

#### Scenario: A store that another build filled

- **WHEN** one build of headwater writes a scan's findings to the store of `local`, and another build opens it
- **THEN** the store's tables are built again from its events before the read, and the read gives the findings

### Requirement: A drive's store syncs while an account's host.toml lists it

The store of a drive SHALL sync with its object while the `host.toml` of
an account in flume's configuration folder, the first in id order whose
file reads and names the drive, lists the store `headwater` among the
drive's `stores`, and SHALL have no backend otherwise
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive`). The
drive `local` SHALL never sync. A `host.toml` whose drive lists other
stores, or none, or gives no `stores`, SHALL refuse no command.

#### Scenario: A host with no host.toml

- **WHEN** a host holds no account's `host.toml` and a scan writes to the drive `d1`
- **THEN** the store `headwater_d1` opens with no backend and opens no connection

#### Scenario: A host.toml whose drive lists no stores

- **WHEN** an account's `host.toml` names the drive `d1` with no `stores` and a scan writes to it
- **THEN** the store `headwater_d1` opens in headwater's state folder with no backend, and holds the findings

#### Scenario: A host.toml that lists the store

- **WHEN** an account's `host.toml` names the drive `d1`, whose `stores` lists `headwater`, and a scan opens `headwater_d1`
- **THEN** the store's backend is the cloud at that file's `cloud_origin`

### Requirement: A command opens the store for one read or one write

A command SHALL open the drive's store only to read the held state or to
write one event, and SHALL shut it before any lookup is asked, so no
command holds the store while a lookup answers.

#### Scenario: A scan and its lookups

- **WHEN** a scan reads its held state, asks npm about lodash, and writes its findings
- **THEN** the store was opened once for the read and once for the write, and was shut while npm was asked

### Requirement: A store another command holds is waited on

An opening that finds the store held by another process SHALL try again
for up to 30 seconds, and then SHALL answer that the store is held,
naming the store; a scan then reads its held state as unread, or leaves
it unwritten, with that reason.

#### Scenario: A store held past the wait

- **WHEN** one process holds `headwater_local` for longer than 30 seconds and a scan reads its held state
- **THEN** the scan finds every tier due, writes nothing, and its report says the held state is unread because another process holds `headwater_local`

### Requirement: A write waits for its push

Where the store has a backend, a command that wrote SHALL wait up to 30
seconds for none of the host's events to wait on the cloud before it
shuts the store. An event still waiting SHALL stay on the host's copy,
and the command SHALL answer as it would have. A read SHALL never wait
for the cloud.

#### Scenario: A cloud that does not answer

- **WHEN** an account's `host.toml` names `d1` and lists its store `headwater`, the cloud answers no connection, and a scan writes its findings to `headwater_d1`
- **THEN** the scan gives its report after waiting at most 30 seconds for the push, and the store on the host holds the findings

### Requirement: An event names its repository by its origin

Each event SHALL name its repository as the owner and name of the
address of its clone's `origin` remote, the last two parts of its path
without `.git`, lowercased, so every checkout of the repository on every
host of the drive names it alike. A clone with no `origin`, or whose
address names no owner and name, SHALL have no held state, naming why.

#### Scenario: Two spellings of one address

- **WHEN** one checkout's `origin` is `git@github.com:BoomdriveDev/headwater.git` and another's is `https://github.com/boomdrivedev/headwater`
- **THEN** both checkouts' events name the repository `boomdrivedev/headwater`

#### Scenario: A clone with no origin

- **WHEN** a scan reads a checkout whose clone has no `origin` remote
- **THEN** it reaches the release lookups of every tier, writes nothing, and its report says the held state is unread because the clone names no `origin`

### Requirement: The store holds no notes and no credential

The store SHALL hold no release's notes and no credential: a `Scanned`
event SHALL give each release's version, tag, date, link, marks, level,
and the facts upstream states of it, and never its notes (C.6, 38).

#### Scenario: A release with notes

- **WHEN** a scan whose GitHub releases lookup reads 40 KiB of notes for a release writes its findings
- **THEN** the `Scanned` event names the release and holds none of its notes

### Requirement: No event of the store is removed or rewritten

headwater SHALL never remove or rewrite an event of its store; every
acknowledgement SHALL stay a row of the store's tables (24, 60).

#### Scenario: An acknowledgement withdrawn

- **WHEN** a release is dismissed and the dismissal is then withdrawn
- **THEN** the store holds both `Acknowledged` events, and both are rows of its tables

### Requirement: The store answers which runs could not read a version

The store SHALL give, for an identity and a lookup, over every repository
of the drive: each run that could not read whether a version holds a
breaking change, with the version and when it was asked; and each
repository's last answer. It SHALL read them from the `Scanned` events it
holds, whichever build of headwater wrote them, in whatever order they
came, and SHALL add no event and no property to its schema (30, 64).

#### Scenario: Two repositories of one drive

- **WHEN** a run for `acme/infra` could not read sluice 0.97.5 at 09:00, and one for `acme/web-app` could not at 10:00
- **THEN** the store gives both for sluice and `timber`, each with its repository, 0.97.5 and its time

#### Scenario: Events that came in another order

- **WHEN** the event of 10:00 is recorded before the event of 09:00
- **THEN** the store gives the same

#### Scenario: Several versions in one run

- **WHEN** one run could not read 0.97.5, 0.97.6 and 0.98.0
- **THEN** the store gives each of the three at that run's time

#### Scenario: A lookup that was not reached

- **WHEN** a run found nothing answering at timber's address
- **THEN** the store gives no version for that run

#### Scenario: Events from before this requirement

- **WHEN** a store holds a `Scanned` event of an older headwater whose lookup failed with `0.98.0 is not offered: timber could not say whether 0.97.5 holds a breaking change: the store did not answer. You can also read what changed and move the pin by hand`
- **THEN** the store gives 0.97.5 at that lookup's time

### Requirement: A write is held whole to its version

headwater SHALL hold the JSON of each event that it writes to the event's
version, as the schema gives it, before it reads the JSON as that event.
It SHALL refuse a property that the version lacks, at any depth, naming
the event and the reason, and SHALL write nothing. A read of an event
that a store gave SHALL leave such a property out.

#### Scenario: A property that the version lacks

- **WHEN** a `v1.Scanned` that its version takes is to be written with one property more, `mood`
- **THEN** the write is refused, saying that `v1.Scanned` is refused and why

#### Scenario: The same property in a read

- **WHEN** a store gives that `v1.Scanned`
- **THEN** it is read, without `mood`
