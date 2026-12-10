# Spec Delta

## MODIFIED Requirements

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
