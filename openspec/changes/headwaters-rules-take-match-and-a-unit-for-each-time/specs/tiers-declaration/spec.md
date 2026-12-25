# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A cadence is a whole number of hours, days or weeks`
- TO: `### Requirement: A cadence is a whole number and one unit`

## MODIFIED Requirements

### Requirement: A cadence is a whole number and one unit

Each cadence, the default tier's among them, SHALL be a text that holds
a whole number and one unit, `s`, `m`, `h`, `d` or `w`, for seconds,
minutes, hours, days or weeks, and SHALL be read as that long a time. A
day is 24 hours. The least cadence SHALL be one hour, and there SHALL be
no greatest (C.7; vocabulary: cadence;
`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Three spellings

- **WHEN** the tiers `hourly`, `favorites` and `slow` give the cadences `12h`, `1d` and `2w`
- **THEN** they are read as twelve hours, one day and fourteen days

#### Scenario: Minutes and seconds

- **WHEN** two tiers give the cadences `90m` and `3600s`
- **THEN** they are read as ninety minutes and one hour

### Requirement: The file is refused where it misnames

The file SHALL be refused, with why, where it does not parse, holds a key
it does not define, leaves out a `[[timber]]` entry's `channel` or a
`[[git]]` entry's `branch`, names a tier `default`, names an identity
that is not a Package URL without a version, names one identity outright
in two `[[timber]]` or `[[git]]` entries or gives one prefix in two, or
gives a cadence that is not a whole number and one unit, or is under an
hour (C.1, C.7; `dependency-channel`).

#### Scenario: An identity with a version

- **WHEN** a tier names the identity `pkg:github/acme/ui@1.0.0`
- **THEN** the file is refused, saying it is not a Package URL without a version

#### Scenario: A cadence in words

- **WHEN** the tier `favorites` gives the cadence `weekly`
- **THEN** the file is refused, naming `[tiers.favorites]` and `cadence`, and saying that `weekly` is not a whole number and one unit

#### Scenario: One producer named on two channels

- **WHEN** a `[[timber]]` entry and a `[[git]]` entry each name `pkg:github/boomdrivedev/schemas` outright
- **THEN** the file is refused, naming `pkg:github/boomdrivedev/schemas` and saying two entries name it

#### Scenario: A branch left out

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` and gives no `branch`
- **THEN** the file is refused, saying the entry gives no `branch`

## ADDED Requirements

### Requirement: A cadence's refusal says what to write

The refusal of a cadence SHALL name the file, the table and the key,
`cadence`, and SHALL say what is wrong with the value and what to write
in its place. For a cadence under the least, it SHALL name the least
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Several parts

- **WHEN** the tier `slow` gives the cadence `1d12h`
- **THEN** the file is refused, naming `[tiers.slow]` and `cadence`, and saying to write `36h`

#### Scenario: A bare number

- **WHEN** `[default]` gives `cadence = 7`
- **THEN** the file is refused, naming `[default]` and `cadence`, saying that `7` has no unit, and giving `7d` in quotes among what to write

#### Scenario: Under the least

- **WHEN** the tier `favorites` gives the cadence `30m`
- **THEN** the file is refused, naming the least time, `1h`

#### Scenario: Neither a text nor a number

- **WHEN** the tier `favorites` gives `cadence = true`
- **THEN** the file is refused, naming `[tiers.favorites]` and `cadence`, and saying to write a length of time in quotes, such as `"1d"`
