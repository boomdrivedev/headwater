## ADDED Requirements

### Requirement: A run captures every tier and asks only the due ones

A run SHALL ask the release lookups of the tiers that are due and of no
others, as a scan does, and SHALL offer one capture for each release
newer than its dependency's pin in every tier, a tier not due from the
answers held, so the keys a run offers never depend on which tiers were
due (9, 15; section 9; millpond C.12).

#### Scenario: A run an hour after another

- **WHEN** a run follows a run that asked every tier by an hour, and every cadence is a day or longer
- **THEN** it reaches no release lookup, and offers the same keys as the run before it (S6)

## MODIFIED Requirements

### Requirement: A run reads one checkout

`headwater capture --raw-dir <dir>` SHALL scan the checkout `--repo`
names, else the `repository` of the JSON file `CAPTURE_CONFIG` names, else
the current directory, writing what it is answered to that checkout's
held state, and SHALL accept `--cursor` and need none, since the pin
alone decides what is new (9; millpond C.1).

#### Scenario: The configuration names the checkout

- **WHEN** a run is started with `CAPTURE_CONFIG` naming a file whose `repository` is a checkout
- **THEN** the run reads that checkout, and writes the held state of that checkout's clone
