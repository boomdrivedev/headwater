# Spec Delta

## MODIFIED Requirements

### Requirement: A scan of a checkout

`headwater scan` SHALL read the checkout `--repo` names, the current
directory by default, ask the bound release lookups about the
dependencies of the tiers that are due, and timber about each package on
a timber channel, and about no others, keep what they answered in the
held state in the store of the drive `--drive` names, and report every
tier on each run, a tier not due from the answers held (15, 31, C.6).

#### Scenario: A scan of the current directory

- **WHEN** `headwater scan` runs in a checkout with a flake
- **THEN** it reports the flake's dependencies in their tiers

#### Scenario: A second scan within every cadence

- **WHEN** `headwater scan` runs in a checkout with no package on a timber channel an hour after a scan that answered for every tier, and every cadence is a day or longer
- **THEN** it reaches no release lookup, and reports every tier with the newer releases the first scan found

#### Scenario: A scan of a named drive

- **WHEN** `headwater scan --drive d1` runs on a host with no `host.toml`
- **THEN** it reads and writes the held state in `headwater_d1`, and opens no connection
