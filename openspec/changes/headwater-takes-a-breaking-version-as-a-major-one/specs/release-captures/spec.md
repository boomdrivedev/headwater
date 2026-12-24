# Spec Delta

## ADDED Requirements

### Requirement: A break makes the capture a major one

A capture's fact `level` SHALL be `major` where the report of any
repository that its facts are stated for names a break since that
repository's pin, whichever pin is oldest; else it SHALL be the level of
the one whose pin is oldest
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: A break under a minor number

- **WHEN** `acme/web-app` pins sluice at 0.97.2 on timber's `stable`, whose head is 0.98.0, and timber says that 0.97.5 holds a breaking change
- **THEN** the capture of 0.98.0 states the level `major`, and the plugin's rule that matches it first is `release-to-a-person`

#### Scenario: The oldest pin on no timber channel

- **WHEN** `acme/infra` pins sluice at 0.97.0 and names it on no channel, `acme/web-app` pins it at 0.97.2 on timber's `stable`, both take it, GitHub's releases and `stable` each list 0.98.0, and timber says that 0.98.0 holds a breaking change
- **THEN** the capture of 0.98.0 states the pin `0.97.0` and the level `major`

#### Scenario: A break in a repository that ignores the package

- **WHEN** `acme/web-app` pins sluice at 0.97.2 and ignores it, `acme/infra` pins it at 0.97.5 and takes it, both on `stable`, whose head is 0.97.6, and timber says that 0.97.5 alone holds a breaking change
- **THEN** the capture of 0.97.6 states the level `patch` and no `breaking-changes`

### Requirement: The lines that say what broke travel in the offer

A capture of a release with a break SHALL carry, as its fact `breaking-changes`,
each line that says what broke since the pin of any repository its facts
are stated for, once, oldest version first; and, for a version with no
such line, one line that says that the version breaks something and that
its notes do not say what, or could not be read, with why. A capture with
no break SHALL carry no such fact, since weir refuses a list of no
values.

#### Scenario: A line from a version between

- **WHEN** `acme/web-app` pins sluice at 0.97.2, 0.98.0 is captured, and 0.97.5's line that says what broke is `**queue**: Rename queue.toml to sluice.toml`
- **THEN** the capture's `breaking-changes` is `["**queue**: Rename queue.toml to sluice.toml"]`, and the pack finds no breach

#### Scenario: No line in the notes

- **WHEN** 0.98.0 breaks something, and its notes hold no line that says what broke
- **THEN** the capture's `breaking-changes` is `["0.98.0 breaks something, and its notes do not say what."]`

#### Scenario: Notes unread

- **WHEN** 0.97.5 breaks something, and its notes are unread with `no history`
- **THEN** the capture's `breaking-changes` is `["0.97.5 breaks something, and its notes could not be read: no history."]`

#### Scenario: No version says

- **WHEN** no version since the pin is said to break something
- **THEN** the capture carries no fact `breaking-changes`

### Requirement: The excerpt and the raw material give each break

The excerpt of a capture with a break SHALL say, after what each
repository pins, each value of its fact `breaking-changes`. Its `repositories.json`
SHALL give each repository's `breaking_changes` against its own pin, beside its
level.

#### Scenario: The excerpt of a break

- **WHEN** `acme/web-app` pins sluice at 0.97.2, 0.98.0 has notes, and its `breaking-changes` is `["**queue**: Rename queue.toml to sluice.toml"]`
- **THEN** the excerpt says `sluice 0.98.0 is released; acme/web-app pins 0.97.2. It breaks something: **queue**: Rename queue.toml to sluice.toml`

#### Scenario: Two repositories, one past the break

- **WHEN** `acme/web-app` pins sluice at 0.97.2 and `acme/infra` at 0.97.5, both take 0.97.6, and 0.97.5 alone breaks something
- **THEN** `repositories.json` gives `acme/web-app` at level `major` with 0.97.5 in its `breaking_changes`, and `acme/infra` at level `patch` with none

### Requirement: The adapter names timber as its trigger

The plugin's adapter declaration SHALL name `timber` as the store whose
events trigger the adapter, so that a channel's move runs it at once and the
run is handed the number of timber's event
(`a-channels-move-runs-each-source-that-reads-it-within-a-minute`).

#### Scenario: The declaration's trigger

- **WHEN** `plugins/boomdrive/adapter.toml` is read
- **THEN** `[adapter.headwater]` holds `trigger` `timber`

### Requirement: A run hands timber the number of the event that triggered it

`headwater capture` SHALL take the number of the event that its run was
handed from the variable `CAPTURE_TRIGGER`, for every checkout it reads, and
SHALL name none where the variable is unset or empty. A value that is no
whole number from 1 to 2^53 − 1 SHALL refuse the run, naming the variable
and the value, before anything is read or asked. No other command SHALL
read it.

#### Scenario: A run that an event triggered

- **WHEN** a run for the drive `d1` starts with `CAPTURE_TRIGGER` `4190` and reads two checkouts that each pin a package on a timber channel
- **THEN** each of its questions to timber names the event 4190

#### Scenario: No number of an event

- **WHEN** a run starts with `CAPTURE_TRIGGER` `soon`
- **THEN** it exits with a failure naming `CAPTURE_TRIGGER` and `soon`, prints no line and asks timber nothing

#### Scenario: A scan with the variable set

- **WHEN** `headwater scan` runs with `CAPTURE_TRIGGER` `4190`
- **THEN** its questions to timber name no event

### Requirement: A run that timber could not answer in time names what it did not read

Where timber does not hold the event a run was handed, the run's
completion SHALL name as failed each package that it would have asked
timber about, with timber's words, and SHALL still offer the captures
that the kept answers give, so that millpond runs the source again and
the trigger still counts as unread.

#### Scenario: The copy stays behind

- **WHEN** a run is handed the event 4190, `acme/web-app` pins sluice on timber's `stable`, timber answers that this computer does not hold event 4190 of `timber_d1` yet, and the kept answer for sluice is 0.97.5
- **THEN** the run offers 0.97.5 as before, and its completion fails sluice with the why `acme/web-app: timber: ` and timber's words

#### Scenario: Nothing kept to give

- **WHEN** timber answers so, and the store keeps no answer for sluice
- **THEN** the run offers nothing for sluice, and its completion still fails sluice with timber's words

### Requirement: A run fails a package whose newer version it could not judge

A run's completion SHALL name as failed each package that is unread since
a lookup could not read whether a version since its pin holds a breaking
change, with the reason the report gives, at each run while that lasts.

#### Scenario: A followed repository with no checkout

- **WHEN** `acme/web-app` pins app at 0.97.2 on timber's `stable`, whose head is 0.98.0, and timber answers of 0.98.0 that no checkout on this host has named acme/app
- **THEN** the run offers no 0.98.0, and its completion fails app with a why that names 0.98.0 and those words
