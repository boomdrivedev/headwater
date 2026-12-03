# mise-description Specification

## Purpose
The mise dependency description (C.2): the tools each tracked `mise.toml`
and `.tool-versions` names, each pinned at the version it names, with the
prefix it names as its range.

## Requirements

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
one on `cargo`, `npm`, `pipx` or `go` that names a package of that
registry, the registry's Package URL. Any other tool SHALL be unread,
saying its backend is not stated in a form headwater reads, or what it
names in place of a package (1, 2, C.2).

#### Scenario: A core tool and a GitHub backend

- **WHEN** `mise.toml` names `node = "22.11.0"` and `"github:jdx/mise" = "2026.10.10"`
- **THEN** their identities are `pkg:github/nodejs/node` and `pkg:github/jdx/mise`

#### Scenario: A short name from mise's registry

- **WHEN** `mise.toml` names `jq = "1.7.1"`
- **THEN** it is unread, saying mise's registry gives its backend and that a backend headwater reads, `github:` among them, written in mise.toml lets headwater read it

#### Scenario: A cargo tool from a git repository

- **WHEN** `mise.toml` names `"cargo:https://github.com/x/y" = "tag:v1.0.0"`
- **THEN** it is unread, saying it names no crate of a registry

#### Scenario: A pipx tool from a repository

- **WHEN** `mise.toml` names `"pipx:psf/black" = "24.10.0"` and `"pipx:git+https://github.com/psf/black.git" = "24.10.0"`
- **THEN** each is unread, saying it names no package of PyPI

### Requirement: A core tool written bare or on its backend

A core tool SHALL be read alike written bare or on mise's `core:`
backend. `java`, a core tool that names no one upstream repository, SHALL
be unread, saying so, and a `core:` tool the table does not hold SHALL be
unread, saying it names no core tool (1, 2, C.2).

#### Scenario: core:node and java

- **WHEN** `mise.toml` names `"core:node" = "22.11.0"` and `java = "21.0.2"`
- **THEN** `core:node` has the identity `pkg:github/nodejs/node`, and `java` is unread, saying it is a core tool that names no one upstream

### Requirement: The pin is the version named, unknown for a prefix

The pin SHALL be the version a tool names where it gives three or more
release numbers, in its identity's normal spelling; a version of fewer, a
prefix, SHALL give an unknown pin and the prefix as its range; `latest`
and any `ref:`, `path:` or `prefix:` version SHALL give an unknown pin,
saying what it names (3, 10, 56, C.2).

#### Scenario: A prefix and latest

- **WHEN** `mise.toml` names `node = "22"` and `"github:cli/cli" = "latest"`
- **THEN** node's pin is unknown with the range `22`, and cli's pin is unknown, naming `latest`

#### Scenario: A pipx tool's pin

- **WHEN** `mise.toml` names `"pipx:black" = "24.1.0-rc1"`
- **THEN** the pin of `pkg:pypi/black` is `24.1.0rc1`, PEP 440's spelling

#### Scenario: A prerelease joined to its last release number

- **WHEN** `mise.toml` names `"pipx:black" = "24.1.0rc1"` and `python = "3.13.0rc2"`
- **THEN** the pin of `pkg:pypi/black` is `24.1.0rc1` and python's is `3.13.0rc2`, each of three release numbers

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
