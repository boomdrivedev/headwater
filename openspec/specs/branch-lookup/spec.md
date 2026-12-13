# branch-lookup Specification

## Purpose
A branch of a repository on GitHub as a dependency channel: its head,
and whether a commit is on its line, which the check and the bump ask
of a dependency that a `[[git]]` entry names (`dependency-channel`).

## Requirements

### Requirement: GitHub answers a branch with the asker's sign-in

The lookup SHALL ask GitHub, through `gh` signed in as the asker and
keeping no credential, about the repository a `pkg:github` identity
names, and SHALL send nothing of the checkout but the owner, the name,
the branch and the commits it asks about (37, 38).

#### Scenario: What GitHub is asked

- **WHEN** the check asks whether boomdrivedev/schemas `stable` holds `3713d313`
- **THEN** GitHub is asked about boomdrivedev/schemas, `stable` and `3713d313`, and of nothing else of the checkout

### Requirement: The branch's head

The lookup SHALL answer a branch's head as the commit GitHub names at
the branch's ref.

#### Scenario: The head of stable

- **WHEN** boomdrivedev/schemas `stable` is at `1a77e0c4`
- **THEN** the lookup answers the head `1a77e0c4`

### Requirement: A commit on the branch's line

The lookup SHALL answer a commit on the branch's line where it is the
branch's head or a commit the head descends from, by GitHub's comparison
of the branch with the commit; and not on its line where the head does
not descend from it or GitHub knows no such commit in the repository.

#### Scenario: A commit the head descends from

- **WHEN** GitHub compares `stable` at `1a77e0c4` with `3713d313` and answers that `3713d313` is behind it
- **THEN** `3713d313` is on `stable`'s line

#### Scenario: A commit of another branch

- **WHEN** GitHub compares `stable` with `9f2c1a07` and answers that the two have diverged
- **THEN** `9f2c1a07` is not on `stable`'s line

### Requirement: A branch GitHub cannot answer is unreached

The lookup SHALL answer unreached, with `gh`'s or GitHub's words, where
`gh` cannot be started or is not signed in, or where GitHub knows no
such repository or branch; and SHALL answer unreached, naming the
identity, for an identity that names no repository on GitHub.

#### Scenario: No such branch

- **WHEN** the binding names the branch `stabel` for boomdrivedev/schemas, and GitHub answers that no such branch exists
- **THEN** the lookup is unreached, carrying GitHub's words and naming `stabel`

#### Scenario: An npm identity on a branch

- **WHEN** a `[[git]]` entry names `pkg:npm/left-pad` outright
- **THEN** the lookup is unreached, saying `pkg:npm/left-pad` names no repository on GitHub
