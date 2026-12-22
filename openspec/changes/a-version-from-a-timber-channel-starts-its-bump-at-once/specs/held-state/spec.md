# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
