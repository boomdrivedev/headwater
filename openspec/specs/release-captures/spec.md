# release-captures Specification

## Purpose
headwater's Boomdrive plugin: the adapter millpond runs, which prints, in
the family's capture contract, one capture for each release newer than
its dependency's pin, so millpond lands each once by its key (statement
section 9; millpond C.1, C.12).

## Requirements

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

### Requirement: One capture per newer release

A run SHALL offer one capture for each release newer than its
dependency's pin, in every tier and among the unplaced, each of source
`release`, its event time the release's date, titled with its label and
version and linked to the release. A dependency a watch list labels SHALL
be keyed `release/<label>/<version>`, and every other
`release/<type>/<namespace>/<name>/<version>` from its Package URL (10;
section 9; millpond C.12).

#### Scenario: Two newer releases of sluice

- **WHEN** a flake pins sluice at 0.97.2, and 0.97.5 and 0.98.0 are newer
- **THEN** the run offers `release/github/boomdrivedev/sluice/0.98.0` and `release/github/boomdrivedev/sluice/0.97.5`, each of source `release`

#### Scenario: The same release on every run

- **WHEN** the same report is captured twice
- **THEN** both runs give the same keys (S6)

#### Scenario: A watch-list entry's key

- **WHEN** a watch-list entry labelled `mise` pins `pkg:github/jdx/mise` at `2026.10.10` and `2026.11.9` is newer
- **THEN** the run offers `release/mise/2026.11.9`

### Requirement: The raw material and the excerpt

Each capture SHALL write under the raw place, at its key, the notes whole
as `notes.md` where upstream wrote any and the release as the lookups
answered it as `release.json`. A release with notes SHALL be its own
excerpt: the notes, asserted by the upstream repository, of kind `ask`,
saying the release is out and what the repository pins, and arguing with
each declaration's location and claims. A release with no notes SHALL
carry no excerpt (11, 12; section 9).

#### Scenario: A patch release's excerpt

- **WHEN** sluice 0.97.5's notes are `## v0.97.5\r\n\r\n- a fix\r\n` and the repository pins 0.97.2
- **THEN** `notes.md` holds those bytes, and the excerpt is of kind `ask`, asserted by `boomdrivedev/sluice`, saying `sluice 0.97.5 is released; the repository pins 0.97.2.`, arguing with `flake.lock#/nodes/sluice` and `flake.nix:42`

### Requirement: The facts travel in the offer

Each capture SHALL carry the release's facts as the report gives them,
and the facts its upstream states, each under its name prefixed
`upstream-` (71, 72; weir C.9).

#### Scenario: A level in the facts

- **WHEN** sluice 0.97.5 is captured against a pin of 0.97.2
- **THEN** its facts hold the level `patch` and the identity `pkg:github/boomdrivedev/sluice`

#### Scenario: Advisories in the facts

- **WHEN** lodash 4.17.21 is captured against a pin of 4.17.20 that GHSA-35jh-r3h4-6jhm names
- **THEN** its facts hold the advisories `["GHSA-35jh-r3h4-6jhm"]`, and the pack finds no breach

#### Scenario: No advisory names the pin

- **WHEN** a release is captured whose dependency's advisories were read and name none of its pins
- **THEN** its facts hold the advisories `none`, never a list of no values, and the pack finds no breach

### Requirement: The completion names what could not be listed

A run SHALL end with one completion counting every capture and failure,
whose failures name each unread declaration by its location, each unread
dependency by its identity, and each release that could not be captured,
as one with no date, each with why. Its lines SHALL pass weir's
conformance pack's adapter checks (1; millpond C.1).

#### Scenario: A tarball input and an unreached lookup

- **WHEN** a flake's `rex` input is a tarball and flume's lookup is unreached, beside two newer releases of sluice
- **THEN** the completion lists four, failing `flake.lock#/nodes/rex` and `pkg:github/boomdrivedev/flume`, and the pack finds no breach

#### Scenario: A repository no lookup is asked about

- **WHEN** the binary captures a checkout whose one input is a tarball
- **THEN** it prints one line, a completion naming `type tarball`, which passes the pack, and reaches no network

#### Scenario: An unreached advisory lookup

- **WHEN** OSV is unreached for lodash with `HTTP 503`, and its release lookup lists 4.17.21, newer than its pin 4.17.20
- **THEN** the run captures lodash 4.17.21 with the advisories `unread`, and the completion fails `pkg:npm/lodash` naming `osv: HTTP 503`

### Requirement: The move travels in the offer

Each capture SHALL carry, among its facts, the move to its release that
each declaration's ecosystem spells, a flake input's pinned at a tag
among them, and a flake or devenv input's on a branch moved to its
branch's head, and none where none is spelled (66; section 9;
`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

#### Scenario: An npm release outside its range

- **WHEN** `react` is declared at `^18.2.0`, pinned at `18.3.1`, and `19.0.0` is newer
- **THEN** the capture of `19.0.0` carries the move `npm install react@19.0.0`

#### Scenario: A flake input

- **WHEN** a flake pins sluice at the ref `v0.97.2`, claimed at `flake.nix:42`, and 0.97.5 is newer, released at the tag `v0.97.5`
- **THEN** the capture of 0.97.5 carries the move `sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: The schema sets on their branch

- **WHEN** a `[[git]]` entry names schemas for `stable`, `devenv.yaml:15` names schemas at the revision `3713d3138a934704e357f70c646e2c693f96c8ba`, and `stable`'s head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` is newer
- **THEN** the capture of `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` is `pkg:github/boomdrivedev/schemas@1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and carries the move `sed -i.orig -E -e '15s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas`

### Requirement: The steps by hand since the pin travel in the offer

Each capture SHALL carry, among its facts, `host-steps`: `unread` where
the notes of any release from the pin up to its release are unread; else
each step those notes name, once, in its order; else `none`, never a
list of no values. Its `release.json` SHALL give the release's
`host_steps` whole (weir C.9;
`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A step named before the release captured

- **WHEN** a flake pins sluice at 0.97.2, 0.97.5's notes name the step `Move queue.toml to sluice.toml on each host.`, and 0.98.0's say that a host takes no step by hand
- **THEN** the captures of 0.97.5 and 0.98.0 each carry `host-steps` `["Move queue.toml to sluice.toml on each host."]`, and the pack finds no breach

#### Scenario: No release since the pin names a step

- **WHEN** a flake pins sluice at 0.97.2, and neither 0.97.5's notes nor 0.98.0's name a step
- **THEN** both captures carry `host-steps` `none`, and the pack finds no breach

#### Scenario: Notes unread beside a step

- **WHEN** a flake pins sluice at 0.97.2, 0.97.5's notes are unread with `HTTP 502`, and 0.98.0's name one step
- **THEN** the capture of 0.98.0 carries `host-steps` `unread`, and its `release.json` gives 0.98.0's step and 0.97.5's notes as unread with `HTTP 502`

#### Scenario: A release no notes lookup reads

- **WHEN** `react` is pinned at `18.3.1`, and npm alone lists `19.0.0`, with no notes
- **THEN** the capture of `19.0.0` carries `host-steps` `none`

### Requirement: A run captures every tier and asks only the due ones

A run SHALL ask the release lookups of the tiers that are due and of no
others, as a scan does, and SHALL offer one capture for each release
newer than its dependency's pin in every tier, a tier not due from the
answers held, so the keys a run offers never depend on which tiers were
due (9, 15; section 9; millpond C.12).

#### Scenario: A run an hour after another

- **WHEN** a run follows a run that asked every tier by an hour, and every cadence is a day or longer
- **THEN** it reaches no release lookup, and offers the same keys as the run before it (S6)

### Requirement: A run offers no release its acknowledgements leave out

A run SHALL offer no capture for a release its report leaves out by an
acknowledgement, and SHALL offer one for each release the report holds,
a skipped one held beside a newer release among them (21, 33).

#### Scenario: A dismissed release

- **WHEN** lodash is pinned at 4.17.20, npm lists 4.17.21 and 4.17.22, and 4.17.21 was dismissed
- **THEN** the run offers a capture of 4.17.22 and none of 4.17.21
