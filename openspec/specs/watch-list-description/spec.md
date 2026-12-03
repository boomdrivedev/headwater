# watch-list-description Specification

## Purpose
The watch list dependency description (C.2, S11): a file of entries, each
naming a dependency's Package URL, its label, its upstream repository, its
tag scheme, its pin and its claims, for the pins only an evaluation of the
repository gives.

## Requirements

### Requirement: The watch list's entries

The description SHALL read each `[[entry]]` of `.config/headwater-watch.toml`,
located at `.config/headwater-watch.toml#/entry/<name>`, its label the
entry's `name`, its identity the Package URL its `purl` names outright,
its pin its `pin`, and its claims its `claims` (2, 40, 53, C.2).

#### Scenario: Fourteen tools

- **WHEN** the watch list holds fourteen entries, one of them `name = "mise"`, `purl = "pkg:github/jdx/mise"`, `pin = "2026.10.10"` and `claims = ["lib/release-sources.nix:42"]`
- **THEN** the description reads fourteen declarations, mise's with the identity `pkg:github/jdx/mise`, the label `mise`, the pin `2026.10.10` and the claim `lib/release-sources.nix:42`

### Requirement: An entry's upstream and tag scheme

An entry's `upstream`, `<owner>/<repo>` on GitHub, SHALL be where upstream
keeps the dependency's releases and notes. Its `tag_prefix` SHALL be the
tag scheme's prefix, `v` where it gives none, and `calendar = true` SHALL
make the scheme a calendar version's (40, 68, C.1, C.3).

#### Scenario: A prefixed tag scheme

- **WHEN** an entry names `upstream = "acme/tools"` and `tag_prefix = "cli-v"`
- **THEN** its declaration states the upstream `pkg:github/acme/tools` and a tag scheme reading `cli-v1.2.3` as `1.2.3`

### Requirement: An entry that misnames is unread

An entry whose `purl` is not a Package URL without a version or whose
`upstream` is not `<owner>/<repo>`, that lacks a `name` or a `pin`, that
gives a key a value not of its type, or that holds a key the file does
not define SHALL be unread with the reason; a file that does not parse,
and each key at the file's top level but its `[[entry]]` tables, SHALL be
one unread declaration at its path, naming why. Every other entry SHALL
be read (1).

#### Scenario: A Package URL with a version

- **WHEN** one entry names `purl = "pkg:github/jdx/mise@2026.10.10"` and another is well formed
- **THEN** the first is unread, saying its purl is not a Package URL without a version, and the second is read

#### Scenario: A misnamed table

- **WHEN** the watch list writes one entry under `[[entries]]` and another, well formed, under `[[entry]]`
- **THEN** one declaration at `.config/headwater-watch.toml` is unread, naming `entries`, and the second entry is read

#### Scenario: An upstream that is no repository and a key of the wrong type

- **WHEN** one entry names `upstream = "https://github.com/acme/tools"`, another `calendar = "yes"`, and a third is well formed
- **THEN** the first is unread, saying its upstream is not `<owner>/<repo>`, the second is unread naming `calendar`, and the third is read

### Requirement: A watch-list entry has no move

An entry's move SHALL be none; a fixer moves the claims it names (26, 66,
C.2).

#### Scenario: Moving mise

- **WHEN** the move of the entry `mise` to `2026.11.9` is asked for
- **THEN** there is none
