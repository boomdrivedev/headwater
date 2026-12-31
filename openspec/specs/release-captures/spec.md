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
object naming at most the `repository` to read or the `repositories` of
the drive to read, and the `drive` whose store keeps their held state,
and no secrets, since the lookups use the asker's own sign-ins (38;
millpond C.1, C.12).

#### Scenario: The declaration read

- **WHEN** millpond reads the plugin's adapter declaration
- **THEN** it names the command `["headwater", "capture"]`, the schema `config.schema.json` and no secrets

#### Scenario: The configuration's schema

- **WHEN** `config.schema.json` is read
- **THEN** it admits an object naming `repository`, or `repositories` as a list of one or more checkouts, with or without `drive`, and refuses one naming both, an empty `repositories`, or any other member

### Requirement: The installed declaration names the program by its full path

`headwater adapter --into <folder>` SHALL write `adapter.toml` and
`config.schema.json` into the folder, the declaration as the plugin holds it
but for its program, named by the full path that the command was started by,
no link followed. It SHALL print the declaration's full path. The plugin's own
file SHALL name no path of one computer.

#### Scenario: The adapter as installed

- **WHEN** `headwater adapter --into <folder>` runs as a bare name, found on `PATH`, or by a relative path
- **THEN** the declaration's program is an absolute path that starts headwater from any folder with an empty `PATH`, and its other fields are those of `plugins/boomdrive/adapter.toml`

#### Scenario: An update of headwater

- **WHEN** the command was started by a link, and an update leads the link to another headwater
- **THEN** the declaration's program is the link, so it starts the new headwater

### Requirement: The installed declaration replaces no other adapter's

`headwater adapter` SHALL replace a declaration of headwater's adapter alone.
Where the folder's `adapter.toml` declares another adapter or cannot be read,
or where the name that the command was started by leads to another program, it
SHALL write nothing, say why on standard error and exit 1.

#### Scenario: A file that declares another adapter

- **WHEN** the folder's `adapter.toml` declares the adapter `feeds` beside headwater's
- **THEN** the command exits 1, naming `feeds`, and the file is as it was

### Requirement: A run reads each checkout its configuration names

`headwater capture --raw-dir <dir>` SHALL scan each checkout `--repo`
names, each flag one, else the `repositories` of the JSON file
`CAPTURE_CONFIG` names, else its `repository`, else the current
directory, each as the repository of the drive its clone's `origin`
names, keeping each one's held state in the store of the drive
`--drive` names, else the configuration's `drive`, else
`HEADWATER_DRIVE`, else `local`; and SHALL accept `--cursor` and need
none (9; millpond C.1).

#### Scenario: The configuration names the checkout

- **WHEN** a run is started with `CAPTURE_CONFIG` naming a file whose `repository` is a checkout
- **THEN** the run reads that checkout, and writes the held state of that checkout's repository

#### Scenario: The configuration names the drive

- **WHEN** a run is started with `CAPTURE_CONFIG` naming a file whose `drive` is `d1`, and no `--drive`
- **THEN** the run reads and writes the held state in `headwater_d1`

#### Scenario: The configuration names the drive's checkouts

- **WHEN** a run is started with `CAPTURE_CONFIG` naming a file whose `repositories` are a checkout of `acme/web-app` and a checkout of `acme/infra`
- **THEN** the run reads both, and writes the held state of each repository

#### Scenario: A checkout that names no repository

- **WHEN** the configuration's `repositories` are a checkout whose clone has no `origin` and a checkout of `acme/web-app`
- **THEN** the run reads `acme/web-app`, and its completion fails the first checkout by its path, saying the clone names no `origin`

#### Scenario: Two checkouts of one repository

- **WHEN** the configuration's `repositories` are two checkouts of `acme/web-app`
- **THEN** the run reads the first, and its completion fails the second by its path, saying it is a second checkout of `acme/web-app`

### Requirement: One capture per newer release

A run SHALL offer one capture for each release newer than the pin of
any repository it reads, in every tier and among the unplaced, each of
source `release`, its event time the release's date, titled with its
label and version and linked to the release. A dependency the watch list
of any repository read labels SHALL be keyed `release/<label>/<version>`,
by the first such in the order read, and every other
`release/<type>/<namespace>/<name>/<version>` (10; section 9).

#### Scenario: Two newer releases of sluice

- **WHEN** a flake pins sluice at 0.97.2, and 0.97.5 and 0.98.0 are newer
- **THEN** the run offers `release/github/boomdrivedev/sluice/0.98.0` and `release/github/boomdrivedev/sluice/0.97.5`, each of source `release`

#### Scenario: The same release on every run

- **WHEN** the same report is captured twice
- **THEN** both runs give the same keys (S6)

#### Scenario: A watch-list entry's key

- **WHEN** a watch-list entry labelled `mise` pins `pkg:github/jdx/mise` at `2026.10.10` and `2026.11.9` is newer
- **THEN** the run offers `release/mise/2026.11.9`

#### Scenario: One release two repositories pin

- **WHEN** a run reads `boomdrivedev/flume` and `boomdrivedev/crew`, each pinning sluice at 0.97.2, and 0.97.5 is newer
- **THEN** the run offers one capture, `release/github/boomdrivedev/sluice/0.97.5`

#### Scenario: A label from a repository at the release

- **WHEN** `acme/tools`'s watch list labels `pkg:github/jdx/mise` `mise` at `2026.11.9`, `acme/web-app` declares it unlabelled at `2026.10.10`, and `2026.11.9` is the newest
- **THEN** the run offers `release/mise/2026.11.9`, offered to `acme/web-app`

### Requirement: The raw material and the excerpt

Each capture SHALL write under the raw place, at its key, the notes whole
as `notes.md` where upstream wrote any, and the release as the report its
facts are stated from gives it as `release.json`. Unless held back, a
release with notes SHALL be its own excerpt: the notes, asserted by the
upstream, of kind `ask`, saying the release is out and what each of those
repositories pins, arguing with their declarations' places, each under its
repository; one with none SHALL carry none (11, 12).

#### Scenario: A patch release's excerpt

- **WHEN** sluice 0.97.5's notes are `## v0.97.5\r\n\r\n- a fix\r\n` and `boomdrivedev/flume` pins 0.97.2
- **THEN** `notes.md` holds those bytes, and the excerpt is of kind `ask`, asserted by `boomdrivedev/sluice`, saying `sluice 0.97.5 is released; boomdrivedev/flume pins 0.97.2.`, arguing with `boomdrivedev/flume/flake.lock#/nodes/sluice` and `boomdrivedev/flume/flake.nix:42`

#### Scenario: Two repositories in the excerpt

- **WHEN** sluice 0.97.5 has notes, `boomdrivedev/flume` pins 0.97.2 at `flake.nix:42`, and `boomdrivedev/crew` pins 0.97.4 at `flake.nix:30`, both taking it
- **THEN** the excerpt says `sluice 0.97.5 is released; boomdrivedev/flume pins 0.97.2, boomdrivedev/crew pins 0.97.4.`, arguing with `boomdrivedev/flume/flake.lock#/nodes/sluice`, `boomdrivedev/flume/flake.nix:42`, `boomdrivedev/crew/flake.lock#/nodes/sluice` and `boomdrivedev/crew/flake.nix:30`

### Requirement: The facts travel in the offer

Each capture SHALL carry the release's facts as the report of the
repository its facts are stated for gives them, and the facts its
upstream states, each under its name prefixed `upstream-` (71, 72;
weir C.9).

#### Scenario: A level in the facts

- **WHEN** sluice 0.97.5 is captured against a pin of 0.97.2
- **THEN** its facts hold the level `patch` and the identity `pkg:github/boomdrivedev/sluice`

#### Scenario: Advisories in the facts

- **WHEN** lodash 4.17.21 is captured against a pin of 4.17.20 that GHSA-35jh-r3h4-6jhm names, and it does not name 4.17.21
- **THEN** its facts hold the advisories `["GHSA-35jh-r3h4-6jhm"]`, and the pack finds no breach

#### Scenario: No advisory names the pin

- **WHEN** a release is captured whose dependency's advisories were read and name none of its pins
- **THEN** its facts hold the advisories `none`, never a list of no values, and the pack finds no breach

### Requirement: The completion names what could not be listed

A run SHALL end with one completion counting every capture and failure,
whose failures name each checkout that names no repository or repeats
one, by its path; each unread declaration by its location and each
unread dependency by its identity, its `why` naming its repository
first; and each release that could not be captured, as one with no
date; each with why. Its lines SHALL pass weir's conformance pack's
adapter checks (1; millpond C.1).

#### Scenario: A tarball input and an unreached lookup

- **WHEN** a flake's `rex` input is a tarball and flume's lookup is unreached, beside two newer releases of sluice
- **THEN** the completion lists four, failing `flake.lock#/nodes/rex` and `pkg:github/boomdrivedev/flume`, and the pack finds no breach

#### Scenario: A repository no lookup is asked about

- **WHEN** the binary captures a checkout whose one input is a tarball
- **THEN** it prints one line, a completion naming `type tarball`, which passes the pack, and reaches no network

#### Scenario: An unreached advisory lookup

- **WHEN** OSV is unreached for lodash with `HTTP 503`, and its release lookup lists 4.17.21, newer than its pin 4.17.20
- **THEN** the run captures lodash 4.17.21 with the advisories `unread`, and the completion fails `pkg:npm/lodash` naming `osv: HTTP 503`

#### Scenario: A failure names its repository

- **WHEN** a run reads `boomdrivedev/crew`, whose report holds flume unread with `github-releases: HTTP 502`
- **THEN** the completion fails `pkg:github/boomdrivedev/flume` with the why `boomdrivedev/crew: github-releases: HTTP 502`

### Requirement: The move travels in the offer

Each capture SHALL carry, among its facts, the move to its release that
each declaration's ecosystem spells, a flake input's pinned at a tag
among them, and a flake or devenv input's on a branch moved to its
branch's head, and none where none is spelled. A flake's inputs at a tag SHALL have one
move together (66; section 9;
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

#### Scenario: A tool's source and its files

- **WHEN** a flake takes cli's source at the ref `v1.2.3`, claimed at `flake.nix:4`, and its file for `x86_64-linux` at the tag `v1.2.3`, claimed at `flake.nix:7`, and 1.3.0 is newer, released at the tag `v1.3.0`
- **THEN** the capture of 1.3.0 carries the move `sed -i.orig -E -e '4s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '7s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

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

A run SHALL ask the release lookups of the tiers that are due, and
timber of each package on a timber channel, and no others, as a scan
does, and SHALL offer one capture for each release newer than its
dependency's pin in every tier, a tier not due from the answers held, so
the keys a run offers never depend on which tiers were due (9, 15;
section 9; millpond C.12).

#### Scenario: A run an hour after another

- **WHEN** a run follows a run that asked every tier by an hour, every cadence is a day or longer, and no package is on a timber channel
- **THEN** it reaches no release lookup, and offers the same keys as the run before it (S6)

#### Scenario: A channel that moved within the hour

- **WHEN** a run follows a run that asked every tier by a minute, sluice is pinned at 0.97.2 on timber's `stable`, and `stable` moved from 0.97.2 to 0.97.5 between them
- **THEN** the second run offers `release/github/boomdrivedev/sluice/0.97.5`, and asks no release lookup but timber

### Requirement: A run offers no release its acknowledgements leave out

A run SHALL offer no capture for a release that every repository's
report leaves out by an acknowledgement, SHALL name in `offered_to` no
repository whose report leaves it out, and SHALL offer one for each
release a report holds, a skipped one held beside a newer release among
them (21, 33).

#### Scenario: A dismissed release

- **WHEN** lodash is pinned at 4.17.20, npm lists 4.17.21 and 4.17.22, and 4.17.21 was dismissed
- **THEN** the run offers a capture of 4.17.22 and none of 4.17.21

#### Scenario: A release dismissed in one repository

- **WHEN** `acme/web-app` and `acme/infra` each pin lodash at 4.17.20, npm lists 4.17.21, and `acme/web-app` dismissed 4.17.21
- **THEN** the run offers a capture of 4.17.21 whose `offered_to` is `["acme/infra"]`

### Requirement: Each capture names the repositories it is offered to

Each capture SHALL state, as its fact `offered_to`, each repository the
run read whose report holds the release as newer than its pin and whose
`[updates] ignore` does not name its identity, each once, in the order
the run read them. A release no repository takes SHALL be captured with
no `offered_to`, since weir refuses a fact of no values (section 9;
`a-releases-capture-names-each-repository-that-takes-it`).

#### Scenario: Two repositories take one release

- **WHEN** a run reads `acme/web-app` and `acme/infra`, each pinning `pkg:cargo/tokio` at `1.43.0`, and `1.43.1` is newer
- **THEN** the run offers one capture, `release/cargo/tokio/1.43.1`, whose `offered_to` is `["acme/web-app", "acme/infra"]`, and the pack finds no breach

#### Scenario: A repository that ignores the package

- **WHEN** `acme/web-app` and `acme/infra` each pin tokio at `1.43.0`, `1.43.1` is newer, and `acme/web-app`'s `[updates] ignore` names `pkg:cargo/tokio`
- **THEN** the capture of `1.43.1` has `offered_to` `["acme/infra"]`

#### Scenario: A repository at the release

- **WHEN** `acme/web-app` pins tokio at `1.43.0`, `acme/infra` at `1.43.1`, and `1.43.1` is the newest
- **THEN** the capture of `1.43.1` has `offered_to` `["acme/web-app"]`, and no capture is offered to `acme/infra`

#### Scenario: No repository takes the release

- **WHEN** the one repository read, `acme/web-app`, pins tokio at `1.43.0`, `1.43.1` is newer, and its `[updates] ignore` names `pkg:cargo/tokio`
- **THEN** the run offers `release/cargo/tokio/1.43.1` with no fact `offered_to`, and the pack finds no breach

### Requirement: A release several repositories use states the oldest pin's facts

A capture's facts SHALL be stated for the repositories it is offered
to, else for every one that uses an older version: the facts, move and
steps by hand of the one whose pin is oldest, the first read where two
are alike or undecided, with `advisories` the advisories it fixes for
any of them, else `unread` where any of theirs are unread, else that
one's word (4, 70, 71; section 9;
`a-releases-capture-names-each-repository-that-takes-it`).

#### Scenario: Two pins of one release

- **WHEN** `acme/web-app` pins tokio at `1.40.0`, `acme/infra` at `1.43.0`, both take it, and `1.43.1` is newer
- **THEN** the capture of `1.43.1` states the pin `1.40.0` and the level `minor`

#### Scenario: An advisory naming the newer pin alone

- **WHEN** `acme/web-app` pins tokio at `1.40.0`, `acme/infra` at `1.43.0`, both take it, `1.43.1` is newer, and `GHSA-rr8g-9fpq-6wmg` names `1.43.0` alone
- **THEN** the capture of `1.43.1` states the advisories `["GHSA-rr8g-9fpq-6wmg"]`

#### Scenario: An advisory the release leaves open

- **WHEN** in the same case `GHSA-rr8g-9fpq-6wmg` names `1.43.1` as well
- **THEN** the capture of `1.43.1` states the advisories `none`

#### Scenario: An older pin in a repository that ignores the package

- **WHEN** `acme/web-app` pins tokio at `1.40.0` and ignores it, `acme/infra` pins it at `1.43.0` and takes it, and `1.43.1` is newer
- **THEN** the capture of `1.43.1` states the pin `1.43.0`, the level `patch` and `offered_to` `["acme/infra"]`

#### Scenario: Steps by hand since the oldest pin

- **WHEN** `boomdrivedev/flume` pins sluice at `0.97.2`, `boomdrivedev/crew` at `0.97.5`, both take it, `0.97.5`'s notes name the step `Move queue.toml to sluice.toml on each host.`, and `0.98.0`'s name none
- **THEN** the capture of `0.98.0` carries `host-steps` `["Move queue.toml to sluice.toml on each host."]`

### Requirement: The raw material names each repository that uses an older version

Each capture SHALL write under the raw place, at its key,
`repositories.json`: each repository the run read whose report holds the
release as newer, in the order read, with whether the release is offered
to it, its pin, and the release's level, advisories, steps by hand and
moves against that pin, and the places of its declarations (section 9;
`a-releases-capture-names-each-repository-that-takes-it`).

#### Scenario: Two repositories in the raw material

- **WHEN** `acme/web-app` pins tokio at `1.40.0` and ignores it, `acme/infra` pins it at `1.43.0` and takes it, and `1.43.1` is newer
- **THEN** `repositories.json` of `release/cargo/tokio/1.43.1` gives `acme/web-app`, not offered, at `1.40.0`, level `minor`, then `acme/infra`, offered, at `1.43.0`, level `patch`

### Requirement: A capture names each lookup that lists its version

A capture's fact `lookup` SHALL name each release lookup that lists the
release for any of the repositories its facts are stated for, each once,
so a version that one of them takes from timber's channel says so
whichever pin is oldest (71; section 9).

#### Scenario: One repository of two on the channel

- **WHEN** `acme/infra` pins sluice at 0.97.0 and names it on no channel, `acme/web-app` pins it at 0.97.2 on timber's `stable`, both take it, and GitHub's releases and `stable` each list 0.97.5
- **THEN** the capture of 0.97.5 states the pin `0.97.0` and the lookups `["github-releases", "timber"]`, and the pack finds no breach

#### Scenario: A pin ten versions behind

- **WHEN** `acme/web-app` pins sluice at 0.88.0 on timber's `stable`, which held ten versions since and whose head is 0.97.5
- **THEN** the run offers one capture of sluice, of 0.97.5, whose `lookup` is `timber`

### Requirement: A break makes the capture a major one

A capture's fact `level` SHALL be `major` where the report of any
repository that its facts are stated for names a break since that
repository's pin, whichever pin is oldest; else it SHALL be the level of
the one whose pin is oldest. A release offered held back SHALL be at
`undecided` all the same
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

A run's completion SHALL name as failed each package that is unread since a
lookup could not read whether a version since its pin holds a breaking
change, with the reason the report gives, at each run while that lasts.

#### Scenario: A followed repository with no checkout

- **WHEN** `acme/web-app` pins app at 0.97.2 on timber's `stable`, whose head is 0.98.0, and timber answers of 0.98.0 that no checkout on this host has named acme/app
- **THEN** a first run offers no 0.98.0, and the completion of each run fails app with a why that names 0.98.0 and those words

### Requirement: A security fix held back is offered at once

A run SHALL offer a held-back release at once where it fixes an advisory
that names the pin of any repository that takes it. Advisories that could not be read
SHALL NOT count as one, nor as none: the offer then waits as any other, and
states them `unread` (43;
`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: An advisory names the pin

- **WHEN** `acme/web-app` pins app at 0.97.2, which GHSA-35jh-r3h4-6jhm names, as it does not 0.98.0, and the first run that cannot read 0.98.0 captures
- **THEN** it offers 0.98.0 with the level `undecided` and the advisories `["GHSA-35jh-r3h4-6jhm"]`, and the default rule that matches it first is `release-advisory`, a person's turn at the priority `high`

#### Scenario: Advisories unread

- **WHEN** in the same case the advisory lookup is unreached
- **THEN** the first run offers no 0.98.0, and a run a day later offers it with the advisories `unread`

### Requirement: Any other release held back is offered a day later

A run SHALL offer any other held-back release once 24 hours have passed
since its `first_unread_at`, for the earliest of the repositories that take it, and
not before.

#### Scenario: A read that failed once

- **WHEN** a run cannot read 0.98.0 at 09:00, and the run at 10:00 reads it
- **THEN** neither run offers 0.98.0 held back, and the second offers it as what the versions say

#### Scenario: A day later

- **WHEN** no run has read 0.98.0 since 09:00 on 8 December, and no advisory names the pin
- **THEN** a run at 08:59 on 9 December offers no 0.98.0, and one at 09:00 offers it with the level `undecided`, which the default rule `release-to-a-person` matches first

#### Scenario: The first run was on another host

- **WHEN** a run on one host could not read 0.98.0 at 09:00 on 8 December, and the first run of another host cannot at 10:00 on 9 December
- **THEN** the second host's run offers 0.98.0

### Requirement: A release held back is offered once under its own key

The capture of a held-back release SHALL have the key of its ordinary
capture with `held-back` after it, whichever run, host or repository offers
it, so that it lands once for each version of each package, and the
ordinary capture still lands once the version is read (S6, 10).

#### Scenario: Two runs and two hosts

- **WHEN** 0.98.0 of sluice is held back, a day has passed, and two runs on two hosts capture
- **THEN** each offers `release/github/boomdrivedev/sluice/0.98.0/held-back`, and the pack finds no breach

#### Scenario: The version is then read

- **WHEN** the next run reads that 0.98.0 holds no breaking change
- **THEN** it offers `release/github/boomdrivedev/sluice/0.98.0` with the level `minor`, and nothing held back

#### Scenario: One repository past the version

- **WHEN** 0.97.5 cannot be read, `stable` is at 0.98.0, `acme/web-app` pins sluice at 0.97.2 and `acme/infra` at 0.97.5, and a day has passed
- **THEN** the run offers 0.98.0 to `acme/infra` under the ordinary key, and to `acme/web-app` under the key that ends in `held-back`

### Requirement: A release held back is offered to the repositories that take it

The capture of a held-back release SHALL state its facts as any capture
does, for the repositories whose report holds it back and whose `[updates]
ignore` does not name its identity, with no fact that marks it as held
back. Where none takes it, a run SHALL offer none.

#### Scenario: Two repositories hold it back

- **WHEN** `acme/web-app` pins sluice at 0.97.2 and `acme/infra` at 0.97.4, and 0.98.0 is held back for both
- **THEN** one capture states the pin `0.97.2` and `offered_to` `["acme/web-app", "acme/infra"]`

#### Scenario: No repository takes it

- **WHEN** the one repository that holds 0.98.0 back ignores sluice
- **THEN** no run offers 0.98.0 held back

### Requirement: The words of a release held back give the reason and two ways out

The excerpt of a held-back release SHALL be headwater's own words, of kind
`ask`, whether or not it has notes: the release, each repository's pin,
since when, each version that could not be read with why, and two ways out,
each with a command that runs as pasted. The first SHALL let timber read
the version, on the computer where headwater runs. The second SHALL be, for
each repository, the move of its pin.

#### Scenario: The two commands

- **WHEN** a flake of `acme/web-app` pins `github:acme/app` at the ref `v0.97.2`, claimed at `flake.nix:42`, and 0.98.0 is held back since timber has no checkout of acme/app
- **THEN** the excerpt gives timber's reason, `git clone https://github.com/acme/app && cd app && timber status --page`, and under `acme/web-app` the move that the ordinary capture of 0.98.0 carries

#### Scenario: A pin whose move no ecosystem spells

- **WHEN** a workflow of `acme/web-app` pins `acme/app` at `v0.97.2` at `.github/workflows/ci.yml:12`, and 0.98.0 is held back
- **THEN** the second way out says to write 0.98.0 in place of the pin, and gives `git grep -n -F -e 'v0.97.2' -- '.github/workflows/ci.yml'`

#### Scenario: No text of a lookup reaches a command

- **WHEN** a version, a pin or a place holds a quote, a space or `$(id)`
- **THEN** each command gives it as one quoted word, and runs nothing of it

### Requirement: A release is offered once its files are there

A run SHALL offer no capture of a newer release while the report of any
repository that takes it names a missing file of it, to that repository or
to another, since a release lands once by its key. The completion SHALL
fail the package once for each such repository, naming the repository, the
version, the file and the reason, so that the source is run again
(`a-channels-move-runs-each-source-that-reads-it-within-a-minute`).

#### Scenario: The first run after the channel moved

- **WHEN** `acme/web-app`'s flake takes cli's file for `x86_64-linux` at `v1.2.3`, `stable` moved to 1.3.0 a minute ago, and the file at `v1.3.0` answers 404
- **THEN** the run offers no 1.3.0, and its completion fails `pkg:github/acme/cli` with the why `acme/web-app: 1.3.0 waits for https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz: HTTP 404`

#### Scenario: The run after the file came

- **WHEN** the next run finds that the file answers 200
- **THEN** it offers `release/github/acme/cli/1.3.0`, and fails nothing for cli

#### Scenario: Another repository that takes no file

- **WHEN** `acme/web-app` waits for a file of cli 1.3.0, and `acme/infra` pins cli's source alone at `v1.2.3` and takes it
- **THEN** the run offers no 1.3.0, and the run after the file came offers it to `["acme/web-app", "acme/infra"]`

#### Scenario: A repository that ignores the package

- **WHEN** `acme/web-app` waits for a file of cli 1.3.0 and its `[updates] ignore` names cli, and `acme/infra` takes cli and waits for none
- **THEN** the run offers 1.3.0 to `["acme/infra"]`

#### Scenario: A file that never came

- **WHEN** `stable` moved to 1.3.0 an hour ago, and the file for `x86_64-linux` is still not there
- **THEN** the run offers 1.3.0 as any other release

### Requirement: The repository keeps each sort of line that a capture prints

The repository SHALL keep, in `answers/capture/`, one file for each sort of
line that `headwater capture` prints, holding the line's bytes alone, and one
for a refused run, holding its words on standard error, its name giving the
exit status. headwater's own code SHALL make each file from made-up upstreams,
with no network, by one command, and a test SHALL fail where a file differs
from what the command prints.

#### Scenario: A field takes another name

- **WHEN** the capture's fact `level` is printed under another name, and the files are as before
- **THEN** the test fails, naming the file, what it holds and what is printed

#### Scenario: A run that could not list everything

- **WHEN** a run's completion fails a checkout, an unread declaration, a package whose version could not be judged, one that waits for a file and one whose advisories were unread
- **THEN** `answers/capture/incomplete.json` holds that completion

#### Scenario: What a release fixes

- **WHEN** one release fixes one of the two advisories that name its pin, one leaves its pin's advisory open, and OSV gave no answer of a third
- **THEN** `advisory.json` names the one fixed alone, `advisory-left-open.json` states `none`, and `release-advisories-unread.json` states `unread`

#### Scenario: A refused run

- **WHEN** `CAPTURE_TRIGGER` is `soon`
- **THEN** the run exits 1 with no line, and `answers/capture/refused.exit-1.txt` holds its words

#### Scenario: The files made anew

- **WHEN** `moon run command:answers` runs
- **THEN** it writes each file, and removes one that no line is printed for
