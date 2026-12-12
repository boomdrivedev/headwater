## MODIFIED Requirements

### Requirement: One event for each scan

Each run that scans at least one tier SHALL write its findings as one
`Scanned` event: the repository, when the scan began, the commit read
and whether it held uncommitted changes, the revision of headwater that
made the findings, each tier it scanned with whether that scan is
complete, and each dependency of the repository state. A run that scans
no tier SHALL write nothing (31, C.6).

#### Scenario: A run that finds one tier due

- **WHEN** a repository has the tiers `favorites` and `default`, only `favorites` is due, and a scan runs
- **THEN** the store gains one `Scanned` event naming `favorites` and not `default`

#### Scenario: A run that finds no tier due

- **WHEN** a scan runs within every tier's cadence
- **THEN** the store gains no event

#### Scenario: The revision that made the findings

- **WHEN** a run of headwater at the revision `9c1786a960ddfa50f30e8739c1130313336b0c18` makes its findings
- **THEN** its `Scanned` event's `headwater` is `9c1786a960ddfa50f30e8739c1130313336b0c18`
