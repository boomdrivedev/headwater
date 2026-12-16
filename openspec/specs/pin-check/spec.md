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
no dependency channel.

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
its channel, and `held`, `refused` or `unreached` with why; a line for
each declaration it could not read: its location, its description, and
`unread` with why, or why and that it can declare no dependency that
the binding names; then a last line counting pins held, refused and
unreached, declarations unread, and dependencies with no dependency
channel.

#### Scenario: One pin refused

- **WHEN** flume's pin `0.32.0` is refused and schemas' pin is held, and `headwater check` runs with no flags
- **THEN** the text gives flume's line with `refused` and why, schemas' line with `held`, and a last line counting one held, one refused, none unreached and none unread

#### Scenario: One declaration unread

- **WHEN** schemas' pin is held, and `Cargo.toml#/dependencies/serde` is unread since `Cargo.lock` does not parse, while the binding names the prefix `pkg:github/boomdrivedev/`
- **THEN** the text gives schemas' line with `held`, a line for `Cargo.toml#/dependencies/serde` with `cargo` and `unread` with why, and a last line counting one held and one unread

### Requirement: One JSON document for a program

`headwater check --json` SHALL print one JSON document holding all the
text gives: each pin with its identity, label, location, pin, channel
and verdict with why, each declaration it could not read with its
location, description, why and whether it fails the check, and the
counts, declarations unread among them.

#### Scenario: JSON for the gate's record

- **WHEN** `headwater check --json` runs and flume's pin is refused
- **THEN** it prints one JSON document whose entry for flume names its pin, `stable` and `refused` with why

#### Scenario: JSON of an unread declaration

- **WHEN** `headwater check --json` runs, `Cargo.toml#/dependencies/serde` is unread in the check's scope, and `go.mod` could not be read outside it
- **THEN** the document's entry for `Cargo.toml#/dependencies/serde` says it fails the check, its entry for `go.mod` says it does not, and its counts hold one unread

### Requirement: The exit says whether every pin is held

The check SHALL exit 0 where every pin it holds to a channel is held,
none among them included, and no declaration in its scope is unread; 1
where any pin is refused or unreached, or any declaration in its scope
is unread; and 2 where it refused its input.

#### Scenario: Every pin held

- **WHEN** every pin of every dependency that has a dependency channel is held, and every declaration in the check's scope was read
- **THEN** the check exits 0

#### Scenario: One pin refused

- **WHEN** one pin is refused and every other is held
- **THEN** the check exits 1

#### Scenario: One declaration in the check's scope unread

- **WHEN** every pin is held, and one declaration in the check's scope is unread
- **THEN** the check exits 1

### Requirement: An unread declaration in the check's scope fails it

A declaration that the check could not read SHALL be unread where its
dependency description can declare a dependency that the binding names:
the check SHALL name it with its location, its description and why it
could not be read, count it as unread, and fail
(`a-gate-check-fails-what-it-cannot-read`;
`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A Cargo.lock that does not parse

- **WHEN** the binding names the prefix `pkg:github/boomdrivedev/` for timber's `stable`, `Cargo.toml` declares `serde`, and `Cargo.lock` does not parse
- **THEN** `Cargo.toml#/dependencies/serde` is unread, naming that the lock `Cargo.lock` does not parse with the parser's words, the check counts one unread declaration, and it exits 1

#### Scenario: A flake input of another type

- **WHEN** the binding names `pkg:github/boomdrivedev/schemas` for the branch `stable`, and the root input `tools` of `flake.lock` is of type `git`
- **THEN** `flake.lock#/nodes/tools` is unread, naming its type, and the check exits 1

#### Scenario: Every pin held and one declaration unread

- **WHEN** every pin of every dependency that has a dependency channel is held, and `package.json` does not parse while the binding names the prefix `pkg:github/boomdrivedev/`
- **THEN** `package.json` is unread, since an npm declaration can name a dependency on GitHub, and the check exits 1

### Requirement: An unread declaration outside the check's scope fails nothing

A declaration that the check could not read, whose dependency
description can declare no dependency that the binding names, SHALL be
named with its location, its description, why it could not be read and
that it can declare no dependency that the binding names; it SHALL not
be counted as unread, and SHALL fail nothing.

#### Scenario: A go.mod that does not parse

- **WHEN** the binding names the prefix `pkg:github/boomdrivedev/` alone, `go.mod` does not parse, and every pin of every dependency that has a dependency channel is held
- **THEN** `go.mod` is named with why and that it can declare no dependency that the binding names, no declaration is counted unread, and the check exits 0

#### Scenario: A flake input of another type where the binding names crates alone

- **WHEN** the binding names `pkg:cargo/weir` alone, for timber's `stable`, and the root input `tools` of `flake.lock` is of type `git`
- **THEN** `flake.lock#/nodes/tools` is named and fails nothing, since a flake input's identity is a GitHub repository's

### Requirement: A description's scope is the types of identity it can declare

A dependency description SHALL be taken to declare a dependency that
the binding names where a `[[timber]]` or `[[git]]` entry names an
identity of a Package URL type that the description can declare, or
gives a prefix that such an identity can begin.

#### Scenario: The types each description can declare

- **WHEN** the check judges a declaration that it could not read
- **THEN** it takes `nix-flake` and `devenv` to declare `github`; `github-actions` `github` and `docker`; `cargo` `cargo` and `github`; `npm` `npm` and `github`; `python` `pypi` and `github`; `go` `golang`; `mise` `github`, `cargo`, `npm`, `pypi` and `golang`; `container-images` `docker`; and `watch-list` every type

#### Scenario: A prefix of a type reaches every description of that type

- **WHEN** the binding names the prefix `pkg:github/boomdrivedev/` and nothing else
- **THEN** a declaration unread by `nix-flake`, `devenv`, `github-actions`, `cargo`, `npm`, `python`, `mise` or `watch-list` fails the check, and one unread by `go` or `container-images` fails nothing

#### Scenario: A prefix shorter than a type

- **WHEN** the binding gives the prefix `pkg:` for timber's `stable`
- **THEN** a declaration unread by any description fails the check

#### Scenario: Every identity each description reads is of its types

- **WHEN** a checkout tracks a file of each description, declaring a dependency of each type that description can declare
- **THEN** each dependency's identity is of a type that the description of each of its declarations can declare
