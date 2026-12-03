## ADDED Requirements

### Requirement: The scan asks about every known pin

`headwater scan` SHALL ask each bound advisory lookup about each
distinct known pin of each declaration of every dependency that lookup
knows, whichever tiers the scan covers, and SHALL ask it about no
unknown pin (18, 59).

#### Scenario: Two declarations and a branch

- **WHEN** a repository declares `pkg:npm/lodash` at 4.17.20 and at 4.17.21, `pkg:npm/left-pad` at an unknown pin, and `pkg:github/boomdrivedev/sluice` at 0.97.2
- **THEN** OSV is asked about lodash at 4.17.20 and at 4.17.21, and about nothing else

#### Scenario: A dependency two tiers name alike

- **WHEN** two tiers name `pkg:npm/lodash` outright and it is declared at 4.17.20
- **THEN** OSV is asked about lodash at 4.17.20, and the unplaced dependency carries its advisories

### Requirement: Advisories in the text for a person

Without `--json`, the text SHALL give, under each affected dependency,
each advisory not withdrawn naming its pins, with its identity, its
aliases, its database's severity where given, the pins it names, its
summary and its link; and SHALL say where a dependency's advisories are
unread, and why (18, 35).

#### Scenario: An affected dependency

- **WHEN** lodash is affected by GHSA-35jh-r3h4-6jhm at 4.17.20 and `headwater scan` runs with no flags
- **THEN** the text gives, under lodash, `GHSA-35jh-r3h4-6jhm`, `CVE-2021-23337`, `HIGH`, `4.17.20`, `Command Injection in lodash` and `https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm`

#### Scenario: Advisories unread

- **WHEN** OSV is unreached for lodash with `HTTP 503`
- **THEN** the text says under lodash that its advisories are unread, naming `osv: HTTP 503`
