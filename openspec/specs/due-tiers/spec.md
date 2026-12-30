# due-tiers Specification

## Purpose
Which of a repository's tiers are due by their cadence, and what a run
reaches by it: the release lookups of the due tiers' dependencies and of
no others, so a tier's cadence decides how often its sources are asked
(A.3).

## Requirements

### Requirement: When a tier is due

A tier SHALL be due where, of its dependencies not asked at each run,
one was never scanned, the newest scan of one was incomplete, or its
cadence has passed since the start of its last complete scan, the
earliest of theirs; and otherwise SHALL not be due. A dependency that
holds a kept answer, and none that stands for its pin now, as one asked
at a later pin does not, SHALL count as never scanned (vocabulary: due,
cadence, complete; 63).

#### Scenario: Never scanned

- **WHEN** a run of a repository that has no held state in the drive's store begins
- **THEN** every tier is due, and the run asks the release lookups of every tier's dependencies

#### Scenario: Its cadence has passed

- **WHEN** the tier `favorites`, of cadence `1d`, began its last complete scan at 2026-12-07T09:00:00Z, and a run is asked at 2026-12-08T09:00:00Z
- **THEN** `favorites` is due

#### Scenario: Within its cadence

- **WHEN** the same tier is asked about at 2026-12-08T08:59:59Z
- **THEN** `favorites` is not due, and falls due at 2026-12-08T09:00:00Z

#### Scenario: A dependency the tier gained

- **WHEN** the tier `family` was completely scanned an hour ago, and the repository state now declares a dependency on no timber channel that `family` names and no scan has read
- **THEN** `family` is due

#### Scenario: A pin earlier than the kept answers'

- **WHEN** the tier `favorites` was completely scanned an hour ago with lodash pinned at 4.17.21, and a checkout pinning lodash at 4.17.20 runs
- **THEN** `favorites` is due in that checkout, and its scan asks lodash's release lookups

### Requirement: A run reaches only the due tiers' release lookups

A run SHALL reach the release lookups of the due tiers' dependencies, of
the dependencies two tiers name alike and of the packages on a timber
channel, and SHALL reach no release lookup of any other dependency (15).

#### Scenario: One tier due of two

- **WHEN** `favorites`, of cadence `1d`, was completely scanned an hour ago, and `default`, of cadence `7d`, was never scanned
- **THEN** the run asks the release lookups of `default`'s dependencies, and no release lookup about a dependency of `favorites`

#### Scenario: Asked again within every cadence

- **WHEN** a run follows a complete scan of every tier by an hour, every cadence is a day or longer, and no package is on a timber channel
- **THEN** it reaches no release lookup, and reports the same newer releases as the run before it (S2)

### Requirement: An incomplete scan leaves its tier due

A tier's scan SHALL be incomplete, and the tier SHALL stay due, where a
release lookup, or an advisory lookup asked about a pin, did not answer of
one of its dependencies not asked at each run; every other dependency SHALL be
reported as usual (16, S3, S15).

#### Scenario: A favorite's lookup unreached

- **WHEN** a run scans `favorites` and npm is unreached for one of its dependencies with `HTTP 502`
- **THEN** that dependency is unread naming `HTTP 502`, and a run an hour later finds `favorites` due and asks its release lookups again

### Requirement: Known to no lookup leaves no tier due

A dependency that no bound release lookup knows SHALL never make its
tier's scan incomplete, and SHALL never keep its tier due (58).

#### Scenario: Container images alone

- **WHEN** the tier `images` names only container images, which no bound release lookup knows, and was scanned an hour ago with a cadence of `1d`
- **THEN** `images` is not due

### Requirement: Two tiers alike stay due

Where two tiers name one dependency alike, both tiers SHALL stay due
while they do, and that dependency's release lookups SHALL be asked on
every run (57, S14).

#### Scenario: Two tiers outright

- **WHEN** the tiers `twin` and `other-twin` each name `pkg:github/max-sixty/worktrunk` outright, and both were scanned an hour ago with a cadence of `7d`
- **THEN** both tiers are due, and the run asks worktrunk's release lookups

### Requirement: Each tier says how it was scanned

A report SHALL say of each tier whether this run asked its release
lookups, when its newest scan began, when its last complete scan began,
whether it is due at the time the report was asked, and when it falls
due where it is not (17).

#### Scenario: A tier not asked

- **WHEN** `favorites`, of cadence `1d`, was completely scanned at 2026-12-08T09:00:00Z, and a run is asked at 2026-12-08T10:00:00Z
- **THEN** the report says `favorites` was not asked, its newest and last complete scans began at 2026-12-08T09:00:00Z, it is not due, and it falls due at 2026-12-09T09:00:00Z

### Requirement: A package on a timber channel is asked at each run

A run SHALL ask timber about each dependency whose dependency channel is
a `[[timber]]` entry, while the binding binds timber, whatever its
tier's cadence and however recently it was asked
(`headwater-scans-a-tier-only-once-its-cadence-has-passed`).

#### Scenario: Two runs a minute apart

- **WHEN** the tier `family`, of cadence `1d`, holds sluice on timber's `stable` and worktrunk on no channel, both were scanned a minute ago, and `stable` has since moved to 0.97.5
- **THEN** the run asks timber about sluice and reports 0.97.5, and asks no release lookup about worktrunk

#### Scenario: timber not bound

- **WHEN** a `[[timber]]` entry names sluice, `[binding] release_lookups` names `github-releases` alone, and sluice was scanned an hour ago in a tier of cadence `1d`
- **THEN** the run asks no release lookup about sluice

### Requirement: A package on a timber channel makes no tier due

Whether a tier is due, whether its scan is complete, and the times of
its scans SHALL be read from its dependencies not asked at each run,
where it has any. A tier that has none SHALL be due at each run, and its
report SHALL give no time it falls due.

#### Scenario: timber unreached in a tier just scanned

- **WHEN** `family`, of cadence `1d`, was completely scanned an hour ago, and a run finds nothing answering at timber's address for sluice
- **THEN** sluice is unread naming the address, `family` is not due, and the next run asks timber about sluice again

#### Scenario: A tool the tier gained on a timber channel

- **WHEN** `family` was completely scanned an hour ago, and the repository state now declares flume, on timber's `stable`, that no scan has read
- **THEN** the run asks timber about flume, `family` is not due, and no other release lookup of `family` is asked

#### Scenario: A tier of timber's packages alone

- **WHEN** every dependency of `family`, of cadence `1d`, is on timber's `stable`, and a run follows another by a minute
- **THEN** the report says `family` was asked and is due, and gives no time it falls due
