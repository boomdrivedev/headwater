# version-rules Specification

## Purpose
The version rules of each dependency's ecosystem (6, 45, 70, C.1, C.3):
how its versions are spelled, ordered and levelled, which mark a
prerelease, and which a declared range admits, so every profile orders
one identity the same way.

## Requirements

### Requirement: Each identity has the rules of its ecosystem

A dependency's version rules SHALL follow from its identity's Package URL
type and its tag scheme: Semantic Versioning for `npm`, `cargo`, `golang`
and `github`; PEP 440 for `pypi`; a calendar version where the tag scheme
of any of its declarations says so, whatever the type; and for every
other type, no rules (6, 45, C.3).

#### Scenario: A PyPI identity

- **WHEN** the rules of `pkg:pypi/fastapi` are asked for
- **THEN** they are PEP 440's

#### Scenario: A calendar tag scheme

- **WHEN** a watch-list entry names `pkg:github/jdx/mise` with a tag scheme that says its versions are calendar versions
- **THEN** its rules are the calendar version's, not Semantic Versioning's

#### Scenario: A calendar scheme beside a flake's

- **WHEN** a watch-list entry names `pkg:github/jdx/mise` with a calendar tag scheme, and a flake input declares `github:jdx/mise/v2026.10.10`
- **THEN** its rules are the calendar version's, and the level of `2026.11.1` against the pin `2026.10.10` is undecided

#### Scenario: A type with no rules

- **WHEN** the rules of `pkg:maven/org.slf4j/slf4j-api` are asked for
- **THEN** there are none, and any two of its versions not spelled alike are undecided

### Requirement: A version in its ecosystem's normal spelling

Every version a profile gives SHALL be in its rules' normal spelling:
Semantic Versioning's with no leading `v`, a Go module's version
included; PEP 440's normalised form; and as written under a calendar
version or no rules (10, C.1).

#### Scenario: A Go module's version

- **WHEN** `go.mod` requires `golang.org/x/text v0.14.0`
- **THEN** the version is `0.14.0`

#### Scenario: A PEP 440 version

- **WHEN** a PyPI dependency is pinned at `1.0.0RC1`
- **THEN** its pin is `1.0.0rc1`

#### Scenario: A tag of a PyPI identity's upstream

- **WHEN** GitHub lists the tag `v2.0.0rc1` of the upstream a `pkg:pypi` identity's declaration states
- **THEN** its version is `2.0.0rc1`, PEP 440's spelling, and one release with the Python index's `2.0.0rc1`

### Requirement: The order by the rules

Two versions of one identity SHALL be ordered by its rules: Semantic
Versioning's precedence where both parse, PEP 440's order where both
parse, and a calendar version's numeric fields compared left to right.
Any other pair SHALL be undecided unless the two are spelled alike (6, 7,
44, 45).

#### Scenario: PEP 440's order

- **WHEN** a PyPI dependency's versions `1.0.0rc1`, `1.0.0` and `1.0.0.post1` are ordered
- **THEN** `1.0.0rc1` is older than `1.0.0`, and `1.0.0` older than `1.0.0.post1`

#### Scenario: Calendar fields

- **WHEN** versions `2026.9.30` and `2026.10.1` of a calendar tag scheme are ordered
- **THEN** `2026.10.1` is newer

### Requirement: The level by the rules

A release's level SHALL be read by its rules from the pin and the version
alone: Semantic Versioning's major, minor and patch numbers; PEP 440's
first three release numbers, a missing one read as zero and a changed
epoch as major; prerelease for a prerelease; and undecided under a
calendar version, under no rules, or where the order is undecided (70,
73, S16).

#### Scenario: A PEP 440 minor

- **WHEN** a PyPI dependency pinned at `2.1` lists `2.2.0`
- **THEN** the level of `2.2.0` is minor

#### Scenario: A changed epoch

- **WHEN** a PyPI dependency pinned at `2.0` lists `1!1.0`
- **THEN** the level of `1!1.0` is major

#### Scenario: A calendar version

- **WHEN** a calendar tag scheme's dependency pinned at `2026.9.30` lists `2026.10.1`
- **THEN** `2026.10.1` is newer, at level undecided

### Requirement: A prerelease by the version's own rules

Where a lookup gives no prerelease mark, a version SHALL be a prerelease
when its rules mark it: Semantic Versioning's pre-release identifiers,
and PEP 440's `a`, `b`, `rc` and `dev` (8, C.3).

#### Scenario: A PEP 440 development release

- **WHEN** a PyPI lookup lists `3.0.0.dev2` with no prerelease mark
- **THEN** it is a prerelease

### Requirement: A range read as its ecosystem writes it

A declaration's range SHALL be read by its ecosystem's own grammar:
npm's range grammar for npm, Cargo's requirement grammar for Cargo, PEP
440's specifiers for Python, and mise's version prefix for mise. A range
its grammar cannot read, or a version it cannot place, SHALL give no mark,
and a mark SHALL never leave a release out (56).

#### Scenario: npm's caret and Cargo's bare requirement

- **WHEN** an npm declaration gives `^1.2.0` and a Cargo declaration gives `1.2`, and both identities list `1.3.0` and `2.0.0`
- **THEN** for each, `1.3.0` is inside its range and `2.0.0` outside it

#### Scenario: PEP 440 specifiers

- **WHEN** a Python declaration gives `>=2.1,<3` and its dependency lists `2.5.0` and `3.0.0`
- **THEN** `2.5.0` is inside the range and `3.0.0` outside it

#### Scenario: A mise prefix

- **WHEN** mise.toml names `node = "22"` and node lists `22.11.0` and `23.1.0`
- **THEN** `22.11.0` is inside the range and `23.1.0` outside it
