# Spec Delta

## ADDED Requirements

### Requirement: Each rule's condition is under match

Each rule of the plugin SHALL hold its condition under the key `match`,
in the one form that weir's reader takes, and no rule SHALL hold `when`
(`every-condition-is-a-match-in-one-form`).

#### Scenario: The keys of each rule

- **WHEN** `plugins/boomdrive/rules.toml` is read as TOML
- **THEN** each of its five rules holds a table under `match`, and none holds a key `when`

#### Scenario: Several facts in one table

- **WHEN** `release-channel-bump` holds `match = { source = "release", level = ["patch", "minor"], lookup = "timber" }`, and a capture of source `release` holds the level `minor` and the lookup `npm`
- **THEN** the rule does not match it
