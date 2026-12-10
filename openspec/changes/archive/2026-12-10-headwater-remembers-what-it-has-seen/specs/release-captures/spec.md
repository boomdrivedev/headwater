# Spec Delta

## MODIFIED Requirements

### Requirement: The adapter's declaration

The plugin SHALL declare its adapter in `plugins/boomdrive/adapter.toml`
as the command `headwater capture`, the schema of its configuration, an
object naming at most the `repository` to read and the `drive` whose
store keeps its held state, and no secrets, since the lookups use the
asker's own sign-ins (38; millpond C.1, C.12).

#### Scenario: The declaration read

- **WHEN** millpond reads the plugin's adapter declaration
- **THEN** it names the command `["headwater", "capture"]`, the schema `config.schema.json` and no secrets

#### Scenario: The configuration's schema

- **WHEN** `config.schema.json` is read
- **THEN** it admits an object naming `repository`, `drive`, both or neither, and refuses any other member

### Requirement: A run reads one checkout

`headwater capture --raw-dir <dir>` SHALL scan the checkout `--repo`
names, else the `repository` of the JSON file `CAPTURE_CONFIG` names, else
the current directory, writing what it is answered to that checkout's
repository's held state in the store of the drive `--drive` names, else
the configuration's `drive`, else `HEADWATER_DRIVE`, else `local`; and
SHALL accept `--cursor` and need none, since the pin alone decides what
is new (9; millpond C.1).

#### Scenario: The configuration names the checkout

- **WHEN** a run is started with `CAPTURE_CONFIG` naming a file whose `repository` is a checkout
- **THEN** the run reads that checkout, and writes the held state of that checkout's repository

#### Scenario: The configuration names the drive

- **WHEN** a run is started with `CAPTURE_CONFIG` naming a file whose `drive` is `d1`, and no `--drive`
- **THEN** the run reads and writes the held state in `headwater_d1`

## ADDED Requirements

### Requirement: A run offers no release its acknowledgements leave out

A run SHALL offer no capture for a release its report leaves out by an
acknowledgement, and SHALL offer one for each release the report holds,
a skipped one held beside a newer release among them (21, 33).

#### Scenario: A dismissed release

- **WHEN** lodash is pinned at 4.17.20, npm lists 4.17.21 and 4.17.22, and 4.17.21 was dismissed
- **THEN** the run offers a capture of 4.17.22 and none of 4.17.21
