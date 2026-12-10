# Spec Delta

## MODIFIED Requirements

### Requirement: The report names its held state

A report SHALL name where its held state is kept, the drive, the store
and the repository it is kept for, whether it was read, and whether this
run wrote it, with why where it was not read or not written. A held
state that could not be written SHALL never keep the report from being
given (28, 29, 30, C.6).

#### Scenario: A held state that cannot be written

- **WHEN** a run's lookups answer and its store's folder cannot be written
- **THEN** the run gives its whole report, and the report says the held state was not written, naming why

#### Scenario: The drive and its store

- **WHEN** a scan of a checkout whose clone's `origin` is `https://github.com/boomdrivedev/headwater` runs with the drive `local`
- **THEN** the report names the drive `local`, the store `headwater_local` and the repository `boomdrivedev/headwater`, read and written
