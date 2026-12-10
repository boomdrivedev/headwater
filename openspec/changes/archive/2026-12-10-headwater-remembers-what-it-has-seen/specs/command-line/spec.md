# Spec Delta

## MODIFIED Requirements

### Requirement: A scan of a checkout

`headwater scan` SHALL read the checkout `--repo` names, the current
directory by default, ask the bound release lookups about the
dependencies of the tiers that are due and of no others, write what they
answered to the held state in the store of the drive `--drive` names,
and report every tier on each run, a tier not due from the answers held
(15, 31, C.6).

#### Scenario: A scan of the current directory

- **WHEN** `headwater scan` runs in a checkout with a flake
- **THEN** it reports the flake's dependencies in their tiers

#### Scenario: A second scan within every cadence

- **WHEN** `headwater scan` runs in a checkout an hour after a scan that answered for every tier, and every cadence is a day or longer
- **THEN** it reaches no release lookup, and reports every tier with the newer releases the first scan found

#### Scenario: A scan of a named drive

- **WHEN** `headwater scan --drive d1` runs on a host with no `host.toml`
- **THEN** it reads and writes the held state in `headwater_d1`, and opens no connection

### Requirement: The text gives each tier's scans

Without `--json`, the text SHALL give with each tier whether this run
asked it, when its newest scan began, and that it is due or when it falls
due; with a lookup that failed beside an answer held, that answer's
time; the drive and the store the held state is kept in; and, where the
held state was not read or not written, why (17, 35, 64).

#### Scenario: A tier not asked

- **WHEN** `favorites`, of cadence `1d`, was completely scanned at 2026-12-08T09:00:00Z, and `headwater scan` runs at 2026-12-08T10:00:00Z with no flags
- **THEN** the text gives with `favorites` that it was not asked, that its newest scan began at 2026-12-08T09:00:00Z, and that it falls due at 2026-12-09T09:00:00Z

#### Scenario: A held answer beside a failure

- **WHEN** npm is unreached for lodash with `HTTP 502`, and npm's answer of 2026-12-07T09:00:00Z is held, and `headwater scan` runs with no flags
- **THEN** the text gives under lodash that npm is unreached with `HTTP 502`, and that its releases are npm's answer of 2026-12-07T09:00:00Z

#### Scenario: The drive named

- **WHEN** `headwater scan` runs with no `--drive` and no `HEADWATER_DRIVE`
- **THEN** the text names the drive `local` and the store `headwater_local`

## ADDED Requirements

### Requirement: An acknowledgement on the command line

`headwater ack <identity>@<version>` SHALL take exactly one of
`--dismiss`, `--skip` and `--withdraw`, and `--by`, `--repo` and
`--drive`, and SHALL print the acknowledgement it kept, naming the
repository, the release, the word, who gave it and when, as text, or as
one JSON document for `--json` (20, 35).

#### Scenario: A skip as JSON

- **WHEN** `headwater ack pkg:npm/lodash@4.17.21 --skip --by Ada --json` runs
- **THEN** it prints one JSON document naming the repository, `pkg:npm/lodash`, `4.17.21`, `skipped`, `Ada` and the time, and exits with success

#### Scenario: No word given

- **WHEN** `headwater ack pkg:npm/lodash@4.17.21` runs with none of `--dismiss`, `--skip` and `--withdraw`
- **THEN** it is refused, saying it takes exactly one, and writes nothing

### Requirement: The text gives acknowledgements

Without `--json`, the text SHALL give under each dependency how many of
its releases its acknowledgements leave out, mark each skipped release
it holds as skipped, and give each acknowledgement that leaves a release
out with its word, who gave it and when (21, 24, 35).

#### Scenario: A dismissed release in the text

- **WHEN** 4.17.21 of lodash, pinned at 4.17.20, was dismissed by Ada, and `headwater scan` runs with no flags
- **THEN** the text gives under lodash that one release is left out, and that 4.17.21 was dismissed by Ada and when
