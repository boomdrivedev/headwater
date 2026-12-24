# Spec Delta

## ADDED Requirements

### Requirement: A tier's cadence in JSON is a number of seconds

A scan's JSON SHALL give each tier's cadence as `cadence_seconds`, a
whole number of seconds, and SHALL give no field `cadence`. The text of
a scan SHALL give the cadence as the tiers declaration spells it
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: A cadence of a day

- **WHEN** the tier `favorites` gives the cadence `1d`, and `headwater scan --json` runs
- **THEN** the tier's `cadence_seconds` is 86400, and the tier holds no `cadence`

#### Scenario: No cadence given

- **WHEN** a repository holds no `.config/headwater.toml`, and `headwater scan --json` runs
- **THEN** the tier `default` gives `cadence_seconds` 604800

#### Scenario: The same tier as text

- **WHEN** the tier `favorites` gives the cadence `90m`, and `headwater scan` runs
- **THEN** the tier's line holds `cadence 90m`
