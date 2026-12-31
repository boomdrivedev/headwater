# command-line Specification

## Purpose
headwater's command line: `headwater scan`, which reports a checkout's
newer releases as text for a person or as the one JSON form a program
reads, from one core (33, 35).

## Requirements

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

### Requirement: One JSON document for a program

`headwater scan --json` SHALL print the report as one JSON document, the
form every surface gives, with each release's notes whole unless
`--notes-bytes` asks for a portion (12, 35).

#### Scenario: JSON with whole notes

- **WHEN** `headwater scan --json` runs with no `--notes-bytes`
- **THEN** it prints one JSON document whose notes are whole

### Requirement: Text for a person

Without `--json`, the scan SHALL print a projection of the same report,
holding nothing the JSON form does not: the repository and commit, each
unread declaration, and each tier with its cadence and each dependency's
labels, identity, pin or why it is unknown, and its state, with each newer
release's version, level, date, link and notes. Notes SHALL be given in
600 bytes by default, cut at a line's end with their whole size, and whole
for `--notes-bytes 0` (12, 35).

#### Scenario: Long notes for a person

- **WHEN** a release's notes run past 600 bytes and `headwater scan` runs with no flags
- **THEN** the text gives their leading lines within 600 bytes and says how many bytes they hold and that `--notes-bytes 0` gives them whole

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

### Requirement: The scan asks about each release an affected dependency could take

`headwater scan` SHALL ask each bound advisory lookup that knows it about
each release its report holds of a dependency an advisory not withdrawn
names, in one round after the pins', and about no release of any other
dependency. Its answers SHALL be kept in no store (18, 71).

#### Scenario: One affected dependency of two

- **WHEN** lodash is pinned at 4.17.20, which an advisory names, with 4.17.21 newer, and react's pin is named by none
- **THEN** OSV is asked about both pins, then about lodash at 4.17.21, and about no release of react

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

### Requirement: The text marks a dependency the repository takes no update of

Without `--json`, the scan SHALL say on the line of each dependency
`[updates] ignore` names that the repository takes no update of it, and
SHALL give its releases as it gives every other dependency's (35;
`a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when`).

#### Scenario: An ignored package in the text

- **WHEN** `[updates] ignore` names `pkg:npm/left-pad`, pinned at `1.2.0`, npm lists `1.3.0`, and `headwater scan` runs with no flags
- **THEN** the line of `pkg:npm/left-pad` says `takes no update ([updates] ignore)`, and `1.3.0` is given under it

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

### Requirement: The text gives each file that is not there yet

The text for a person SHALL give, under a newer release, one line for each
of its missing files, with the file's address and the reason.

#### Scenario: One missing file

- **WHEN** a scan's newer release 1.3.0 of cli has the missing file `https://github.com/acme/cli/releases/download/v1.3.0/cli-aarch64-darwin.tar.gz`, with the reason `HTTP 404`
- **THEN** the text gives, under that release, `not there yet: https://github.com/acme/cli/releases/download/v1.3.0/cli-aarch64-darwin.tar.gz (HTTP 404)`
