## MODIFIED Requirements

### Requirement: One capture per newer release

A run SHALL offer one capture for each release newer than its
dependency's pin, in every tier and among the unplaced, each of source
`release`, its event time the release's date, titled with its label and
version and linked to the release. A dependency a watch list labels SHALL
be keyed `release/<label>/<version>`, and every other
`release/<type>/<namespace>/<name>/<version>` from its Package URL (10;
section 9; millpond C.12).

#### Scenario: Two newer releases of sluice

- **WHEN** a flake pins sluice at 0.97.2, and 0.97.5 and 0.98.0 are newer
- **THEN** the run offers `release/github/boomdrivedev/sluice/0.98.0` and `release/github/boomdrivedev/sluice/0.97.5`, each of source `release`

#### Scenario: The same release on every run

- **WHEN** the same report is captured twice
- **THEN** both runs give the same keys (S6)

#### Scenario: A watch-list entry's key

- **WHEN** a watch-list entry labelled `mise` pins `pkg:github/jdx/mise` at `2026.10.10` and `2026.11.9` is newer
- **THEN** the run offers `release/mise/2026.11.9`

## ADDED Requirements

### Requirement: The move travels in the offer

Each capture SHALL carry, among its facts, the move to its release that
each declaration's ecosystem spells, and none where no ecosystem spells
one (66; section 9).

#### Scenario: An npm release outside its range

- **WHEN** `react` is declared at `^18.2.0`, pinned at `18.3.1`, and `19.0.0` is newer
- **THEN** the capture of `19.0.0` carries the move `npm install react@19.0.0`

#### Scenario: A flake input

- **WHEN** a flake pins sluice at 0.97.2 and 0.97.5 is newer
- **THEN** the capture of 0.97.5 carries no move
