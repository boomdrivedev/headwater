# due-tiers Specification

## Purpose
Which of a repository's tiers are due by their cadence, and what a run
reaches by it: the release lookups of the due tiers' dependencies and of
no others, so a tier's cadence decides how often its sources are asked
(A.3).

## Requirements

### Requirement: When a tier is due

A tier SHALL be due where one of its dependencies was never scanned,
where the newest scan of one of its dependencies was incomplete, or where
its cadence has passed since the start of its last complete scan, the
earliest of its dependencies' last complete scans; and otherwise SHALL
not be due. A dependency that holds a kept answer, and none that stands
for its pin now, as one asked at a later pin does not, SHALL count as
never scanned (vocabulary: due, cadence, complete; 63).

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

- **WHEN** the tier `family` was completely scanned an hour ago, and the repository state now declares a dependency `family` names that no scan has read
- **THEN** `family` is due

#### Scenario: A pin earlier than the kept answers'

- **WHEN** the tier `favorites` was completely scanned an hour ago with lodash pinned at 4.17.21, and a checkout pinning lodash at 4.17.20 runs
- **THEN** `favorites` is due in that checkout, and its scan asks lodash's release lookups

### Requirement: A run reaches only the due tiers' release lookups

A run SHALL reach the release lookups of the due tiers' dependencies and
of the dependencies two tiers name alike, and SHALL reach no release
lookup of a dependency whose tier is not due (15).

#### Scenario: One tier due of two

- **WHEN** `favorites`, of cadence `1d`, was completely scanned an hour ago, and `default`, of cadence `7d`, was never scanned
- **THEN** the run asks the release lookups of `default`'s dependencies, and no release lookup about a dependency of `favorites`

#### Scenario: Asked again within every cadence

- **WHEN** a run follows a complete scan of every tier by an hour, and every cadence is a day or longer
- **THEN** it reaches no release lookup, and reports the same newer releases as the run before it (S2)

### Requirement: An incomplete scan leaves its tier due

A tier's scan SHALL be incomplete, and the tier SHALL stay due, where a
release lookup or an advisory lookup asked about one of its dependencies
did not answer; every other dependency SHALL be reported as usual (16,
S3, S15).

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
