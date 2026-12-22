# Spec Delta

## ADDED Requirements

### Requirement: An entry gives the type of the commits that move its pins

A `[[timber]]` or `[[git]]` entry MAY hold `commit`, the type of the
commit that moves a pin of a dependency whose dependency channel it is:
`fix`, `feat` or `chore`. It SHALL be `chore` where the entry holds none
and for a dependency no entry names
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: A flake that carries flume to others

- **WHEN** a `[[timber]]` entry names the prefix `pkg:github/boomdrivedev/` with no `commit`, and another names `pkg:github/boomdrivedev/flume` outright with `commit = "fix"`
- **THEN** the type is `fix` for flume, `chore` for sluice and `chore` for lodash, which no entry names

#### Scenario: A branch's entry

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` for `stable` with `commit = "feat"`
- **THEN** the type is `feat` for schemas

### Requirement: A commit type of no form refuses the file

The file SHALL be refused, naming the value and the three types, where
an entry's `commit` is none of `fix`, `feat` and `chore` (C.1, C.7).

#### Scenario: Another type

- **WHEN** a `[[timber]]` entry gives `commit = "docs"`
- **THEN** the file is refused, naming `docs`, `fix`, `feat` and `chore`

#### Scenario: Another type in a branch's entry

- **WHEN** a `[[git]]` entry gives `commit = "fix!"`
- **THEN** the file is refused, naming `fix!`, `fix`, `feat` and `chore`
