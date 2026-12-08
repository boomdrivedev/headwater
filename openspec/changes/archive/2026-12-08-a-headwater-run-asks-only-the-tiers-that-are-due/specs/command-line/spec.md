## ADDED Requirements

### Requirement: The text gives each tier's scans

Without `--json`, the text SHALL give with each tier whether this run
asked it, when its newest scan began, and that it is due or when it falls
due; with a lookup that failed beside an answer held, that answer's
time; and, where the held state was not read or not written, why (17,
35, 64).

#### Scenario: A tier not asked

- **WHEN** `favorites`, of cadence `1d`, was completely scanned at 2026-12-08T09:00:00Z, and `headwater scan` runs at 2026-12-08T10:00:00Z with no flags
- **THEN** the text gives with `favorites` that it was not asked, that its newest scan began at 2026-12-08T09:00:00Z, and that it falls due at 2026-12-09T09:00:00Z

#### Scenario: A held answer beside a failure

- **WHEN** npm is unreached for lodash with `HTTP 502`, and npm's answer of 2026-12-07T09:00:00Z is held, and `headwater scan` runs with no flags
- **THEN** the text gives under lodash that npm is unreached with `HTTP 502`, and that its releases are npm's answer of 2026-12-07T09:00:00Z

## MODIFIED Requirements

### Requirement: A scan of a checkout

`headwater scan` SHALL read the checkout `--repo` names, the current
directory by default, ask the bound release lookups about the
dependencies of the tiers that are due and of no others, write what they
answered to the held state, and report every tier on each run, a tier not
due from the answers held (15, 31).

#### Scenario: A scan of the current directory

- **WHEN** `headwater scan` runs in a checkout with a flake
- **THEN** it reports the flake's dependencies in their tiers

#### Scenario: A second scan within every cadence

- **WHEN** `headwater scan` runs in a checkout an hour after a scan that answered for every tier, and every cadence is a day or longer
- **THEN** it reaches no release lookup, and reports every tier with the newer releases the first scan found
