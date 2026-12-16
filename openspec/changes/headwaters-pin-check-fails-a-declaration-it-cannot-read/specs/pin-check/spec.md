## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: A dependency that has no dependency channel is not asked about

The check SHALL ask about no dependency whose identity no `[[timber]]`
or `[[git]]` entry names, and SHALL count those dependencies as having
no dependency channel.

#### Scenario: A third party's package

- **WHEN** the checkout declares `pkg:npm/lodash` at `4.17.21`, and no entry names it
- **THEN** no channel is asked about lodash, and the check counts one dependency with no dependency channel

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
