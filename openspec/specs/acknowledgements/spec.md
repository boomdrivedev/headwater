# acknowledgements Specification

## Purpose
The acknowledgements a person gives on a release (A.5): how one is
given and kept in the held state, which one decides, what a report
leaves out by them, and how every one stays readable.

## Requirements

### Requirement: An acknowledgement is given only by an explicit request

`headwater ack <identity>@<version>` with one of `--dismiss`, `--skip`
or `--withdraw` SHALL give that word on one release of one dependency
the checkout `--repo` declares, as one `Acknowledged` event naming the
repository, the identity, the version, the word, who gave it and when.
It SHALL reach no lookup, and nothing else SHALL give one: a moved pin
never does (20, 24).

#### Scenario: A release dismissed

- **WHEN** `headwater ack pkg:npm/lodash@4.17.21 --dismiss --by 'Ada <ada@example.com>'` runs in a checkout that declares lodash
- **THEN** the store holds one `Acknowledged` event naming the repository, `pkg:npm/lodash`, `4.17.21`, `dismissed`, `Ada <ada@example.com>` and the time, and no lookup was reached

#### Scenario: A pin moved past a release

- **WHEN** a fixer moves lodash's pin to 4.17.21 and the next scan runs
- **THEN** the store holds no `Acknowledged` event for 4.17.21

### Requirement: Who gives an acknowledgement

An acknowledgement SHALL name who `--by` names, else the asker's git
identity in the checkout, its `user.name` and `<user.email>`. headwater
SHALL record the name as given and never authenticate it. A request
that names no one where git gives no identity SHALL be refused, saying
so, and write nothing (20).

#### Scenario: No one named

- **WHEN** `headwater ack pkg:npm/lodash@4.17.21 --skip` runs where git's `user.name` is `Ada` and `user.email` is `ada@example.com`
- **THEN** the acknowledgement names `Ada <ada@example.com>`

### Requirement: An acknowledgement names its release by its one identity

The request's version SHALL be read by the dependency's own version
rules and kept in their normal spelling, so it names the release a
report names (10). A version those rules cannot read, or an identity the
checkout does not declare, SHALL refuse the request naming it, and write
nothing.

#### Scenario: A tag's spelling

- **WHEN** a flake pins `pkg:github/boomdrivedev/sluice` by tags spelt `v0.98.0`, and `headwater ack pkg:github/boomdrivedev/sluice@v0.98.0 --dismiss` runs
- **THEN** the acknowledgement names the version `0.98.0`

#### Scenario: An identity not declared

- **WHEN** `headwater ack pkg:npm/left-pad@1.3.0 --dismiss` runs in a checkout that declares no `left-pad`
- **THEN** the request is refused naming `pkg:npm/left-pad`, and the store holds no new event

### Requirement: A dismissed release is left out

A report SHALL leave out a release whose deciding acknowledgement is
`dismissed`, and SHALL count, for its dependency, the releases its
acknowledgements leave out (21, S5).

#### Scenario: A dismissed release and a newer one

- **WHEN** lodash is pinned at 4.17.20, 4.17.21 is dismissed, and npm later lists 4.17.22
- **THEN** the report holds 4.17.22 and not 4.17.21, and counts one release left out by acknowledgements

### Requirement: A skipped release waits for a newer one

A report SHALL leave out a release whose deciding acknowledgement is
`skipped` until a newer release that is not withdrawn is listed, and
then SHALL hold that newer release with the skipped one beside it (21).

#### Scenario: Skipped and no newer release

- **WHEN** lodash is pinned at 4.17.20, npm lists 4.17.21 alone, and 4.17.21 is skipped
- **THEN** the report holds no release of lodash, and counts one left out by acknowledgements

#### Scenario: Skipped and a newer release listed

- **WHEN** npm then lists 4.17.22, not withdrawn
- **THEN** the report holds 4.17.22 and 4.17.21, 4.17.21 marked skipped

#### Scenario: Skipped and a newer release withdrawn

- **WHEN** npm lists 4.17.22 marked withdrawn, and nothing newer
- **THEN** the report holds 4.17.22 with its withdrawn mark and leaves out 4.17.21

### Requirement: The latest acknowledgement of a release decides

Of the acknowledgements of one release, the one given latest SHALL
decide, and `withdrawn` SHALL leave the release as if no acknowledgement
had been given; of two given at one time, the choice SHALL never depend
on which was recorded first (60).

#### Scenario: A dismissal withdrawn

- **WHEN** 4.17.21 of lodash is dismissed at 09:00 and withdrawn at 10:00
- **THEN** the next report holds 4.17.21, and both acknowledgements stay readable

### Requirement: An acknowledgement never hides an advisory

An acknowledgement SHALL never change a pin, a version order or an
advisory: a dependency an advisory names at one of its pins SHALL be
reported as affected, naming the advisory, whatever its
acknowledgements say (22, S10).

#### Scenario: The fix dismissed

- **WHEN** an advisory names lodash's pin 4.17.20, and 4.17.21, which fixes it, is dismissed
- **THEN** the report leaves out 4.17.21, and gives lodash as affected, naming the advisory

### Requirement: A report that disregards every acknowledgement

`headwater scan --disregard-acknowledgements` SHALL give the report the
pins alone decide: every release it would hold had no acknowledgement
been given, none counted as left out by acknowledgements (23).

#### Scenario: A dismissed release disregarded

- **WHEN** 4.17.21 of lodash is dismissed, and `headwater scan --disregard-acknowledgements` runs
- **THEN** the report holds 4.17.21

### Requirement: Every acknowledgement stays readable

Every report that holds a dependency SHALL give every acknowledgement
the held state keeps of its releases, oldest first, each with its
version, word, who gave it and when, whether or not its release is
still in any report (24).

#### Scenario: A release the pin has passed

- **WHEN** 4.17.21 of lodash was dismissed, and lodash's pin moved to 4.17.22
- **THEN** the report gives lodash with the dismissal of 4.17.21, who gave it and when

### Requirement: An acknowledgement belongs to the repository

An acknowledgement SHALL hold for every asker and every checkout of the
repository on every host of the drive, whoever gave it (61).

#### Scenario: Another checkout of the repository

- **WHEN** 4.17.21 of lodash is dismissed in one checkout, and another checkout whose clone's `origin` names the same repository scans with the same drive
- **THEN** the second checkout's report leaves out 4.17.21

### Requirement: An acknowledgement not written is said

Where the held state cannot be read or written, `headwater ack` SHALL
write nothing, say why, and exit with a failure.

#### Scenario: A store held by another process

- **WHEN** another process holds `headwater_local` for longer than 30 seconds and `headwater ack pkg:npm/lodash@4.17.21 --dismiss` runs
- **THEN** it exits with a failure, saying another process holds `headwater_local`, and no acknowledgement is kept
