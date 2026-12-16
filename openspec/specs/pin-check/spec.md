# pin-check Specification

## Purpose
`headwater check`, the required check of a consumer's main gate: it
holds each pin of each dependency that has a dependency channel to that
channel, and refuses a pin the channel never held
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
`each-pin-on-main-is-on-its-dependency-channel`).

## Requirements

### Requirement: The check reads a checkout and its binding

`headwater check` SHALL read the checkout that `--repo` names, else the
current directory, with its `.config/headwater.toml`, and SHALL hold
each pin of each declaration of every dependency that has a dependency
channel to that channel
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: Two declarations of one producer

- **WHEN** the binding names `pkg:github/boomdrivedev/flume` for timber's `stable` channel, and the checkout declares flume at `0.31.2` in `flake.lock` and at `0.31.0` in `mise.toml`
- **THEN** the check asks whether `stable` held `0.31.2` and whether it held `0.31.0`, and gives each pin with its location

### Requirement: The check writes nothing

The check SHALL write nothing: it SHALL open no store, keep no notes,
and change no file of the checkout or of headwater's folders, and SHALL
ask every pin's channel on every run, whatever a scan holds
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A check after a scan

- **WHEN** `headwater check` runs in a checkout an hour after a scan that answered for every tier
- **THEN** it asks each pin's dependency channel, opens no store, and leaves the checkout's tracked and untracked files as they were

### Requirement: A timber channel held a version its chain moved it to

A pin of a dependency whose dependency channel is a `[[timber]]` entry
SHALL be held where the channel's head, or a promotion of its chain,
moved the channel to the pin's version, by the dependency's version
rules; and otherwise SHALL be refused, saying the channel never held it
and naming the channel's head (`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A version only beta held

- **WHEN** flume is pinned at `0.32.0`, the binding names flume for `stable`, and `stable` was promoted to `0.31.0` and then `0.31.2`, while `beta` holds `0.32.0`
- **THEN** the pin is refused, saying flume's `stable` never held `0.32.0` and that its head is `0.31.2`

#### Scenario: A version the channel held and has left

- **WHEN** flume is pinned at `0.31.0`, and `stable` was promoted to `0.31.0` and then `0.31.2`
- **THEN** the pin is held by `stable`

### Requirement: A branch held a commit on its line

A pin of a dependency whose dependency channel is a `[[git]]` entry
SHALL be held where the commit its declaration's lock records is the
branch's head or a commit the head descends from; and otherwise SHALL be
refused, saying the commit is not on the branch
(`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A commit only another branch holds

- **WHEN** the binding names `pkg:github/boomdrivedev/schemas` for the branch `stable`, and `flake.lock` locks the input `schemas` at `9f2c1a07`, which `stable` does not descend from
- **THEN** the pin is refused, saying `9f2c1a07` is not on boomdrivedev/schemas `stable`

#### Scenario: A commit behind the head

- **WHEN** `flake.lock` locks `schemas` at `3713d313`, and `stable`'s head `1a77e0c4` descends from it
- **THEN** the pin is held by `stable`

#### Scenario: A revision in devenv.lock only beta held

- **WHEN** the binding names schemas for the branch `stable`, and `devenv.lock` locks the input `schemas` at `9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5`, which `stable` does not descend from
- **THEN** the pin at `devenv.lock#/nodes/schemas` is refused, saying `9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5` is not on boomdrivedev/schemas `stable`, and the check exits 1

### Requirement: A pin the check cannot show held fails it

A pin SHALL be refused where it gives nothing its channel can be asked
about, a timber channel's pin unknown or a branch's commit not recorded,
naming why; and SHALL be unreached, naming the lookup's words, where its
channel cannot be asked. Either SHALL fail the check
(`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A pin at a branch for a timber channel

- **WHEN** the binding names sluice for timber's `stable`, and `flake.lock` records sluice at the ref `main`, so its pin is unknown
- **THEN** the pin is refused, naming that its pin is unknown and `main`

#### Scenario: No timber serving process

- **WHEN** the binding names flume for timber's `stable`, and nothing answers at timber's address
- **THEN** flume's pin is unreached, naming the address and that `timber status --page` in a checkout of boomdrivedev/flume starts it, and the check fails

### Requirement: A dependency that has no dependency channel is not asked about

The check SHALL ask about no dependency whose identity no `[[timber]]`
or `[[git]]` entry names, and SHALL count those dependencies as having
no dependency channel. An unread declaration SHALL be named, and SHALL
fail nothing.

#### Scenario: A third party's package

- **WHEN** the checkout declares `pkg:npm/lodash` at `4.17.21`, and no entry names it
- **THEN** no channel is asked about lodash, and the check counts one dependency with no dependency channel

### Requirement: A binding the check cannot read refuses it

Where `.config/headwater.toml` is refused, the check SHALL ask nothing,
name the refusal, and exit 2, since it cannot know any pin's channel.

#### Scenario: A misspelt release lookup

- **WHEN** `[binding] release_lookups` names `timbr`
- **THEN** the check asks no channel, names `timbr` in its refusal, and exits 2

### Requirement: The text gives each pin and the counts

Without `--json`, the check SHALL print a line for each pin it holds to
a channel: the dependency's label or identity, the pin, its location,
its channel, and `held`, `refused` or `unreached` with why; then a last
line counting pins held, refused and unreached, and dependencies with
no dependency channel.

#### Scenario: One pin refused

- **WHEN** flume's pin `0.32.0` is refused and schemas' pin is held, and `headwater check` runs with no flags
- **THEN** the text gives flume's line with `refused` and why, schemas' line with `held`, and a last line counting one held, one refused and none unreached

### Requirement: One JSON document for a program

`headwater check --json` SHALL print one JSON document holding all the
text gives: each pin with its identity, label, location, pin, channel
and verdict with why, the unread declarations, and the counts.

#### Scenario: JSON for the gate's record

- **WHEN** `headwater check --json` runs and flume's pin is refused
- **THEN** it prints one JSON document whose entry for flume names its pin, `stable` and `refused` with why

### Requirement: The exit says whether every pin is held

The check SHALL exit 0 where every pin it holds to a channel is held,
none among them included; 1 where any is refused or unreached; and 2
where it refused its input.

#### Scenario: Every pin held

- **WHEN** every pin of every dependency that has a dependency channel is held
- **THEN** the check exits 0

#### Scenario: One pin refused

- **WHEN** one pin is refused and every other is held
- **THEN** the check exits 1

### Requirement: An archive input is a pin held to its tool's channel

Each archive input of a flake SHALL be a pin of its tool, held to the
tool's dependency channel by its version as an input at a tag is, and
given with its own location
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: flume's source and its archives on stable

- **WHEN** the binding names flume for timber's `stable`, which was promoted to `0.56.0`, and `flake.lock` pins flume at `v0.56.0` by the input `flume` and by its archive inputs `flume-aarch64-darwin`, `flume-aarch64-linux` and `flume-x86_64-linux`
- **THEN** the check holds four pins of flume by `stable`, one at each input's location, `flake.lock#/nodes/flume-aarch64-darwin` among them

#### Scenario: An archive only beta held

- **WHEN** the address of `flume-aarch64-linux` names the tag `v0.57.0`, which only `beta` held, and `stable`'s head is `0.56.0`
- **THEN** the pin at `flake.lock#/nodes/flume-aarch64-linux` is refused, naming it by its label: `flume-aarch64-linux's stable never held 0.57.0; its head is 0.56.0`, and the check fails
