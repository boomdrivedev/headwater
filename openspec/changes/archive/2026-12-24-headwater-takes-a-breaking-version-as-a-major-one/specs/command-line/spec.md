# Spec Delta

## ADDED Requirements

### Requirement: The text gives each break of a release

Without `--json`, the scan SHALL print, under a release that names a
break since the pin and before its notes, each version that breaks
something with each line that says what broke, or that its notes do not
say what or could not be read, with why, and nothing for a release with
none (12, 35).

#### Scenario: A break in a version between

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.98.0, 0.97.5 breaks something, and its line is `**queue**: Rename queue.toml to sluice.toml`
- **THEN** the text gives 0.98.0 at level `major`, and under it `breaking change in 0.97.5: **queue**: Rename queue.toml to sluice.toml`

#### Scenario: No line to give

- **WHEN** 0.97.5 breaks something, and its notes hold no line that says what broke
- **THEN** the text gives, under 0.98.0, `breaking change in 0.97.5: its notes do not say what`
