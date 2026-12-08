## ADDED Requirements

### Requirement: A cadence is a whole number of hours, days or weeks

Each cadence, the default tier's among them, SHALL be spelt as a whole
number greater than nought followed by `h` for hours, `d` for days or
`w` for weeks, and SHALL be read as that long a time (C.7; vocabulary:
cadence).

#### Scenario: Three spellings

- **WHEN** the tiers `hourly`, `favorites` and `slow` give the cadences `12h`, `1d` and `2w`
- **THEN** they are read as twelve hours, one day and fourteen days

## MODIFIED Requirements

### Requirement: The file is refused where it misnames

The file SHALL be refused, with why, where it does not parse, holds a key
it does not define, names a tier `default`, names an identity that is
not a Package URL without a version, or gives a cadence that is not a
whole number of hours, days or weeks (C.1, C.7).

#### Scenario: An identity with a version

- **WHEN** a tier names the identity `pkg:github/acme/ui@1.0.0`
- **THEN** the file is refused, saying it is not a Package URL without a version

#### Scenario: A cadence in words

- **WHEN** the tier `favorites` gives the cadence `weekly`
- **THEN** the file is refused, naming `favorites` and saying its cadence is not a whole number of hours, days or weeks
