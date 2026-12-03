# Spec Delta

## Purpose

The mise dependency description (C.2): the tools each tracked `mise.toml`
and `.tool-versions` names, each pinned at the version it names, with the
prefix it names as its range.

## ADDED Requirements

### Requirement: The tools of mise.toml and .tool-versions

The description SHALL read each tool of `[tools]` in every `mise.toml`
the checkout tracks, located at `<path>#/tools/<tool>`, and each line of
every tracked `.tool-versions`, located at `<path>:<line>`. A tool given
several versions SHALL be one declaration for each, and each SHALL be
labelled by the tool as written (4, 40, 53, C.2).

#### Scenario: A list of versions

- **WHEN** `mise.toml` names `python = ["3.12.7", "3.11.10"]`
- **THEN** it gives two declarations of one dependency, whose pin is `3.11.10`

#### Scenario: A table with a version

- **WHEN** `mise.toml` names `node = { version = "22.11.0" }`
- **THEN** it gives one declaration pinned at `22.11.0`

### Requirement: A mise identity

A core tool SHALL have the identity `pkg:github/<owner>/<repo>` of its
upstream's repository, as headwater's table of core tools gives it. A tool
on the `github` or `ubi` backend SHALL have `pkg:github/<owner>/<repo>`;
one on `cargo`, `npm`, `pipx` or `go`, the Package URL of that registry.
Any other tool SHALL be unread, saying its backend is not stated in a form
headwater reads (1, 2, C.2).

#### Scenario: A core tool and a GitHub backend

- **WHEN** `mise.toml` names `node = "22.11.0"` and `"github:jdx/mise" = "2026.10.10"`
- **THEN** their identities are `pkg:github/nodejs/node` and `pkg:github/jdx/mise`

#### Scenario: A short name from mise's registry

- **WHEN** `mise.toml` names `jq = "1.7.1"`
- **THEN** it is unread, saying mise's registry gives its backend and that a backend headwater reads, `github:` among them, written in mise.toml lets headwater read it

### Requirement: The pin is the version named, unknown for a prefix

The pin SHALL be the version a tool names where it gives three or more
release numbers; a version of fewer, a prefix, SHALL give an unknown pin
and the prefix as its range; `latest` and any `ref:`, `path:` or
`prefix:` version SHALL give an unknown pin, saying what it names (3, 56,
C.2).

#### Scenario: A prefix and latest

- **WHEN** `mise.toml` names `node = "22"` and `"github:cli/cli" = "latest"`
- **THEN** node's pin is unknown with the range `22`, and cli's pin is unknown, naming `latest`

### Requirement: A mise.toml that does not parse is unread

A `mise.toml` that does not parse SHALL be one unread declaration at its
path with the reason (1).

#### Scenario: A broken mise.toml

- **WHEN** `mise.toml` is not TOML
- **THEN** the description reads no tool from it and one unread declaration at `mise.toml`

### Requirement: The move mise spells

The move to a version SHALL be `mise use <tool>@<version>`, the tool as
the declaration writes it (66, C.2).

#### Scenario: Moving node

- **WHEN** the move of node, declared `node = "22.11.0"`, to `22.12.0` is asked for
- **THEN** it is `mise use node@22.12.0`
