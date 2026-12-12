## MODIFIED Requirements

### Requirement: The file is refused where it misnames

The file SHALL be refused, with why, where it does not parse, holds a key
it does not define, leaves out a `[[timber]]` entry's `channel` or a
`[[git]]` entry's `branch`, names a tier `default`, names an identity
that is not a Package URL without a version, names one identity outright
in two `[[timber]]` or `[[git]]` entries or gives one prefix in two, or
gives a cadence that is not a whole number of hours, days or weeks (C.1,
C.7; `dependency-channel`).

#### Scenario: An identity with a version

- **WHEN** a tier names the identity `pkg:github/acme/ui@1.0.0`
- **THEN** the file is refused, saying it is not a Package URL without a version

#### Scenario: A cadence in words

- **WHEN** the tier `favorites` gives the cadence `weekly`
- **THEN** the file is refused, naming `favorites` and saying its cadence is not a whole number of hours, days or weeks

#### Scenario: One producer named on two channels

- **WHEN** a `[[timber]]` entry and a `[[git]]` entry each name `pkg:github/boomdrivedev/schemas` outright
- **THEN** the file is refused, naming `pkg:github/boomdrivedev/schemas` and saying two entries name it

#### Scenario: A branch left out

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` and gives no `branch`
- **THEN** the file is refused, saying the entry gives no `branch`

## ADDED Requirements

### Requirement: A git entry names a branch

`[[git]]` entries SHALL name, outright by `identities` or by
`prefixes`, the identities whose dependency channel is a branch of their
repository on GitHub, each with its `branch` (`dependency-channel`;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The schema sets on stable

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` with the branch `stable`
- **THEN** the dependency channel of `pkg:github/boomdrivedev/schemas` is its branch `stable`

### Requirement: Each identity's dependency channel is its closest entry

An identity's dependency channel SHALL be the `[[timber]]` or `[[git]]`
entry that names it outright, else the one whose prefix of it is
longest; an identity no entry names SHALL have none
(`dependency-channel`).

#### Scenario: A branch outright beside a timber prefix

- **WHEN** a `[[timber]]` entry names the prefix `pkg:github/boomdrivedev/` for `stable`, and a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` outright for the branch `stable`
- **THEN** schemas' dependency channel is the branch `stable`, flume's is timber's `stable`, and lodash has none

#### Scenario: The longer prefix

- **WHEN** a `[[timber]]` entry names the prefix `pkg:github/boomdrivedev/` for `stable`, and another names `pkg:github/boomdrivedev/crew` for `beta`
- **THEN** crew's dependency channel is timber's `beta`, and flume's is timber's `stable`
