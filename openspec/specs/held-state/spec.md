# held-state Specification

## Purpose
headwater's held state and its store, the git directory (B.6, C.6): what
headwater keeps of its own for one repository so a run need not reach a
lookup it reached within a tier's cadence, where it is kept, and how two
runs share it (A.7).

## Requirements

### Requirement: The held state stands in the clone's git directory

The held state SHALL be kept under `headwater/` in the clone's common git
directory, never in the repository's content, and every worktree of one
clone SHALL read and write the same held state (28, 50, C.6).

#### Scenario: Two worktrees of one clone

- **WHEN** a run in one worktree of a clone scans every tier, and a run in a second worktree of the same clone follows it within every tier's cadence
- **THEN** the second run reaches no release lookup, and neither run changes a file of either worktree's content

### Requirement: Kept by identity and lookup

The held state SHALL keep each release lookup's last answer for each
identity, with the time it was asked, and each identity's newest scan
and last complete scan, by identity and lookup and never by repository
state, so a run of any checkout, with uncommitted changes or without,
writes it as any other does (63).

#### Scenario: A checkout at another commit

- **WHEN** a run of a checkout with uncommitted changes asks npm about `pkg:npm/lodash`, and a run of a checkout of the same clone at another commit, whose tier of lodash is not due, follows it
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

Reading the held state SHALL give it with the version it was read at.
Writing SHALL replace it whole, or leave it as it was, and SHALL succeed
only where the held state is still at the version read (30, 48, 49).

#### Scenario: Two writes from one version

- **WHEN** two writes are made from the held state read at one version
- **THEN** the first succeeds, the second is refused as no longer at the version read, and the held state is the first write's

### Requirement: Two runs at once are as if one ran after the other

Two runs of one repository at once SHALL leave the held state as if one
had run after the other: each lookup's answer kept for what it answers
for, the later answer winning, and nothing half written (30, S8).

#### Scenario: Two runs that finish out of order

- **WHEN** a run started at 10:00 and a run started at 10:01 both ask npm about `pkg:npm/lodash`, the first also asks GitHub's releases about `pkg:github/boomdrivedev/sluice`, and the 10:01 run writes first
- **THEN** the held state keeps npm's 10:01 answer for lodash and GitHub's 10:00 answer for sluice

### Requirement: The held state can be discarded

Everything in the held state SHALL be discardable: where it is deleted,
the next run SHALL find every tier due, and while every lookup answers as
it did, SHALL report what the last run did with no field changed but
the times it gives (29, S9).

#### Scenario: The held state deleted

- **WHEN** a run scans every tier, the held state is then deleted, and the next run's lookups answer as they did
- **THEN** the next run reaches the release lookups of every tier, and its report equals the first run's but for its times

### Requirement: A held state that cannot be read is never written over

Where the held state cannot be read, a run SHALL find every tier due,
SHALL write nothing, and its report SHALL say the held state is unread,
with why. A checkout in no git repository SHALL be read so, its reason
saying it has no git directory (28, 29).

#### Scenario: A held state that does not parse

- **WHEN** the held state's file holds text that is not the held state's form
- **THEN** the run reaches the release lookups of every tier, leaves the file as it was, and its report says the held state is unread, naming why

#### Scenario: No git directory

- **WHEN** a run reads a directory that is in no git repository
- **THEN** it reaches the release lookups of every tier, writes nothing, and its report says the held state is unread because the checkout has no git directory
