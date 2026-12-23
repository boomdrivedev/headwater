# Spec Delta

## MODIFIED Requirements

### Requirement: A run captures every tier and asks only the due ones

A run SHALL ask the release lookups of the tiers that are due, and
timber of each package on a timber channel, and no others, as a scan
does, and SHALL offer one capture for each release newer than its
dependency's pin in every tier, a tier not due from the answers held, so
the keys a run offers never depend on which tiers were due (9, 15;
section 9; millpond C.12).

#### Scenario: A run an hour after another

- **WHEN** a run follows a run that asked every tier by an hour, every cadence is a day or longer, and no package is on a timber channel
- **THEN** it reaches no release lookup, and offers the same keys as the run before it (S6)

#### Scenario: A channel that moved within the hour

- **WHEN** a run follows a run that asked every tier by a minute, sluice is pinned at 0.97.2 on timber's `stable`, and `stable` moved from 0.97.2 to 0.97.5 between them
- **THEN** the second run offers `release/github/boomdrivedev/sluice/0.97.5`, and asks no release lookup but timber

## ADDED Requirements

### Requirement: A capture names each lookup that lists its version

A capture's fact `lookup` SHALL name each release lookup that lists the
release for any of the repositories its facts are stated for, each once,
so a version that one of them takes from timber's channel says so
whichever pin is oldest (71; section 9).

#### Scenario: One repository of two on the channel

- **WHEN** `acme/infra` pins sluice at 0.97.0 and names it on no channel, `acme/web-app` pins it at 0.97.2 on timber's `stable`, both take it, and GitHub's releases and `stable` each list 0.97.5
- **THEN** the capture of 0.97.5 states the pin `0.97.0` and the lookups `["github-releases", "timber"]`, and the pack finds no breach

#### Scenario: A pin ten versions behind

- **WHEN** `acme/web-app` pins sluice at 0.88.0 on timber's `stable`, which held ten versions since and whose head is 0.97.5
- **THEN** the run offers one capture of sluice, of 0.97.5, whose `lookup` is `timber`
