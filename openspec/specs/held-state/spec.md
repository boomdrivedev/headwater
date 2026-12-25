# held-state Specification

## Purpose
headwater's held state and its store, the git directory (B.6, C.6): what
headwater keeps of its own for one repository so a run need not reach a
lookup it reached within a tier's cadence, where it is kept, and how two
runs share it (A.7).

## Requirements

### Requirement: Kept by identity and lookup

The held state SHALL keep, for the repository, each release lookup's
last answer for each identity, with the time it was asked and the pin
it was asked at, and each identity's newest scan and last complete
scan, by identity and lookup and never by repository state, so a run of
any checkout, with uncommitted changes or without, writes it as any
other does (63).

#### Scenario: A checkout at another commit

- **WHEN** a run of a checkout with uncommitted changes asks npm about `pkg:npm/lodash`, and a run of a checkout of the same repository at another commit, pinning lodash alike and whose tier of lodash is not due, follows it
- **THEN** the second run reports lodash from npm's answer to the first, with that answer's time

### Requirement: A failure never erases the last answer

Where a release lookup that answered for an identity fails for it
later, the held state SHALL keep the last answer and its time beside the
failure and its time, and SHALL replace the last answer only with a
later answer (64).

#### Scenario: npm answered yesterday and fails today

- **WHEN** npm listed `pkg:npm/lodash` at 2026-12-07T09:00:00Z and is unreached for it with `HTTP 502` at 2026-12-08T09:00:00Z
- **THEN** the held state keeps npm's listing of 2026-12-07T09:00:00Z for lodash, and beside it the failure `HTTP 502` of 2026-12-08T09:00:00Z

### Requirement: A write is all or nothing at the version read

Reading the held state SHALL give it with the version it was read at,
the count of the repository's events. Writing SHALL commit a scan's
findings, or an acknowledgement, as one event, or leave the held state
as it was, and SHALL succeed only where the repository's held state is
still at the version read; a scan refused so SHALL read again and write
again (30, 48, 49).

#### Scenario: Two writes from one version

- **WHEN** two writes are made from the held state read at one version
- **THEN** the first succeeds, the second is refused as no longer at the version read, and the held state holds the first write's event alone

### Requirement: Two runs at once are as if one ran after the other

Two runs of one repository at once, on one host or on two hosts of the
drive, SHALL leave the held state as if one had run after the other:
each lookup's answer kept for what it answers for, the later answer
winning, every acknowledgement standing untouched, and nothing half
written (30, S8).

#### Scenario: Two runs that finish out of order

- **WHEN** a run started at 10:00 and a run started at 10:01 both ask npm about `pkg:npm/lodash`, the first also asks GitHub's releases about `pkg:github/boomdrivedev/sluice`, and the 10:01 run writes first
- **THEN** the held state keeps npm's 10:01 answer for lodash and GitHub's 10:00 answer for sluice

#### Scenario: A run beside an acknowledgement

- **WHEN** a run reads the held state, a release of lodash is then dismissed, and the run writes its findings
- **THEN** the run reads again and writes, and the dismissal stands

### Requirement: The held state can be discarded

Everything in the held state but the acknowledgements SHALL be
discardable: where a repository's scans are absent from the store, the
next run SHALL find every tier due, and while every lookup answers as it
did, SHALL report what the last run did with no field changed but the
times it gives (29, S9).

#### Scenario: The held state deleted

- **WHEN** a run scans every tier, the store is then left with the repository's acknowledgements alone, and the next run's lookups answer as they did
- **THEN** the next run reaches the release lookups of every tier, and its report equals the first run's but for its times, every acknowledgement still applied

### Requirement: A held state that cannot be read is never written over

Where the held state cannot be read, a run SHALL find every tier due,
SHALL write nothing, and its report SHALL say the held state is unread,
with why: the store does not open, another process holds it past the
wait, the checkout is in no git repository, or its clone names no
`origin` (28, 29).

#### Scenario: A held state that does not parse

- **WHEN** the store's folder holds an event log that is not one LiveStore reads
- **THEN** the run reaches the release lookups of every tier, leaves the folder as it was, and its report says the held state is unread, naming why

#### Scenario: A store that does not open

- **WHEN** the store's folder cannot be made
- **THEN** the run reaches the release lookups of every tier, writes nothing, and its report says the held state is unread, naming the folder and why

#### Scenario: No git directory

- **WHEN** a run reads a directory that is in no git repository
- **THEN** it reaches the release lookups of every tier, writes nothing, and its report says the held state is unread because the checkout has no git directory

### Requirement: The held state stands in headwater's store for the drive

The held state SHALL be kept for a repository of the drive in
headwater's store for the drive, never in the repository's content and
never in the clone's git directory, so every checkout of the repository
on every host of the drive reads and writes one held state (28, 50, 61,
C.6).

#### Scenario: Two clones of one repository

- **WHEN** a run in one clone scans every tier, and a run in a second clone whose `origin` names the same repository follows it, with the same drive and within every tier's cadence
- **THEN** the second run reaches no release lookup, and neither run changes a file of either checkout's content or either clone's git directory

### Requirement: One event for each scan

Each run that scans at least one tier by its cadence SHALL write its
findings as one `Scanned` event: the repository, when the scan began,
the commit read and whether it held uncommitted changes, the revision of
headwater that made the findings, each such tier with whether its scan
is complete, and each dependency of the repository state. A run that
scans no such tier SHALL write nothing, save where timber's answer
changed (31, C.6).

#### Scenario: A run that finds one tier due

- **WHEN** a repository has the tiers `favorites` and `default`, only `favorites` is due, and a scan runs
- **THEN** the store gains one `Scanned` event naming `favorites` and not `default`

#### Scenario: A run that finds no tier due

- **WHEN** a scan runs within every tier's cadence, and no package is on a timber channel
- **THEN** the store gains no event

#### Scenario: The revision that made the findings

- **WHEN** a run of headwater at the revision `9c1786a960ddfa50f30e8739c1130313336b0c18` makes its findings
- **THEN** its `Scanned` event's `headwater` is `9c1786a960ddfa50f30e8739c1130313336b0c18`

### Requirement: What a scan keeps of a dependency

A `Scanned` event SHALL give each dependency's identity, labels, tier and
pin; the advisories naming its pins, or that they are unread; that it is
unread, where it is; and, for each release lookup asked of it, the
answer's time and either the releases at or after its pin, each with its
level against that pin, or the failure with its reason. Of an unknown
pin it SHALL give each lookup's newest release (3, 63, 64, 70).

#### Scenario: Releases at and after the pin

- **WHEN** npm lists 4.17.19, 4.17.20 and 4.17.21 of lodash, pinned at 4.17.20
- **THEN** the event gives npm's answer for lodash as 4.17.20 and 4.17.21, 4.17.21 at level patch, and not 4.17.19

#### Scenario: A pin unknown

- **WHEN** a dependency's pin is unknown and npm lists 1.0.0 and 2.0.0
- **THEN** the event gives npm's answer for it as 2.0.0 alone

### Requirement: A kept answer stands only for a pin at or after its own

A kept answer SHALL stand for a dependency only while the pin it was
asked at is the dependency's pin, or before it, by the version order,
and a pin that is unknown SHALL take only an answer asked at an unknown
pin; the releases the answer gives SHALL then be those newer than the
dependency's pin now, and those whose order against it is undecided. A
dependency that holds a kept answer, and none that stands for its pin,
SHALL count as never scanned (8, 63).

#### Scenario: A checkout at a later pin

- **WHEN** npm's kept answer for lodash was asked at pin 4.17.20 and lists 4.17.21 and 4.17.22, and a checkout pinning 4.17.21 runs within the tier's cadence
- **THEN** that checkout's report gives 4.17.22 alone from the kept answer, and no lookup is reached

#### Scenario: A checkout at an earlier pin

- **WHEN** npm's only kept answer for lodash was asked at pin 4.17.21, and a checkout pinning 4.17.20 runs within the tier's cadence
- **THEN** lodash counts as never scanned, and its tier is due

### Requirement: Notes are kept on the host

The notes a scan reads SHALL be kept whole on the host, under
headwater's data folder, `$XDG_DATA_HOME/headwater`, else
`~/.local/share/headwater`, by identity, release and notes lookup, and
never in the store. A release a report holds whose notes this host
keeps none of SHALL have its notes unread, saying this host keeps none,
until its tier's next scan reads them (12, 54, 55, C.6).

#### Scenario: A held tier on a second host

- **WHEN** a scan on one host reads 0.98.0's notes of sluice from GitHub's releases, and a scan on a second host of the drive, with no notes kept, follows it within the tier's cadence
- **THEN** the second host's report holds 0.98.0 with its notes unread, saying this host keeps none, and reaches no release lookup

#### Scenario: The notes read again

- **WHEN** the tier then falls due on the second host and its scan runs
- **THEN** the report gives 0.98.0's notes whole, and the second host keeps them

### Requirement: An event past the sync's cap is never half written

A scan whose `Scanned` event is larger than the sync's cap on one
message SHALL write nothing, and its report SHALL say the held state
was not written, naming the event's size and the cap; the report itself
SHALL be given whole (30).

#### Scenario: A scan too large for one event

- **WHEN** a scan's lookups list so many releases that its `Scanned` event would pass the cap
- **THEN** the store gains no event, and the report gives every release and says the held state was not written, naming the size and the cap

### Requirement: An ask of timber is written only where its answer changed

A run that finds no tier due by its cadence SHALL write one `Scanned`
event where timber's answer for a package differs from the one held for
its pin in anything but the time it was asked, and nothing where every
one is as held. Its report SHALL give the answer of this run and its
time either way.

#### Scenario: The channel has not moved

- **WHEN** sluice is pinned at 0.97.2, timber's answer held for it is 0.97.5, and a run a minute later is answered 0.97.5
- **THEN** the store gains no event, and the report gives 0.97.5 with the later run's time and says nothing was written since timber answered as held

#### Scenario: The channel moved

- **WHEN** the next run is answered 0.97.6
- **THEN** the store gains one `Scanned` event that names no tier and holds timber's answer of 0.97.6 for sluice

#### Scenario: timber unreached twice

- **WHEN** two runs in turn find nothing answering at timber's address, after an answer was held
- **THEN** the first writes one event that holds the failure, and the second writes none

### Requirement: A kept release keeps the versions that break something

A `Scanned` event SHALL give, among the facts that upstream states of a
release, as `breaking`, each version newer than the pin and not newer
than the release that its lookup says breaks something, and no such fact
where there is none; and SHALL give the release's level as a report does.
It SHALL hold no line of their notes
(`a-headwater-scan-keeps-its-findings-as-one-event-without-notes`).

#### Scenario: The event of a break

- **WHEN** a scan of sluice pinned at 0.97.2 is answered 0.98.0, with 0.90.0 and 0.97.5 as versions that break something
- **THEN** the event gives 0.98.0 at level major with the upstream fact `breaking` `["0.97.5"]`, and holds no text of 0.97.5's notes

#### Scenario: No break

- **WHEN** a scan is answered with no version that breaks something
- **THEN** the event gives its releases with no upstream fact `breaking`

### Requirement: A kept break stands while timber does not answer

A release that a report gives from a kept answer SHALL have the level and
the `breaking_changes` that the answer's versions give against the pin now, and
its upstream facts SHALL NOT hold `breaking` (64).

#### Scenario: timber unreached after a break was read

- **WHEN** a run was answered 0.98.0 of sluice with 0.97.5 as a version that breaks something, and in the next run nothing answers at timber's socket
- **THEN** sluice is unread, and its report holds 0.98.0 at level major, naming 0.97.5

#### Scenario: A pin past the break

- **WHEN** the checkout then pins sluice at 0.97.5, and nothing answers
- **THEN** its report holds 0.98.0 at level minor, with no break

### Requirement: The notes of a version that breaks something are kept on the host

The notes that a scan reads of a version that breaks something SHALL be
kept on the host as a listed release's are, and a kept answer SHALL give
that version's lines from them. Where the host keeps none, the version
SHALL be given as unread, saying so (54, 55, C.6).

#### Scenario: The host that read them

- **WHEN** a run read 0.97.5's notes from timber as those of a version that breaks something, and in the next run timber does not answer
- **THEN** the report gives 0.97.5's line

#### Scenario: Another host

- **WHEN** a second host of the drive, which keeps no notes of sluice, gives its report from that kept answer
- **THEN** its report holds the release at level major, and gives 0.97.5 as unread, saying this host keeps none of its notes
