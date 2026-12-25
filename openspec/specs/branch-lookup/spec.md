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

### Requirement: The branch's head is its one release

As the release lookup `branch`, the lookup SHALL list one release for
each identity whose dependency channel is a branch: the branch's head.
Its version and its tag SHALL be the head's commit in full, its date the
commit's committer date, and its link the commit's page on GitHub. It
SHALL never be marked a prerelease or withdrawn
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The head of stable as a release

- **WHEN** a scan asks the lookup about `pkg:github/boomdrivedev/schemas` on the branch `stable`, whose head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` GitHub dates `2026-12-11T18:04:00Z`
- **THEN** the lookup lists one release, at the version and tag `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, dated `2026-12-11T18:04:00Z`, linked to `https://github.com/boomdrivedev/schemas/commit/1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, neither a prerelease nor withdrawn

#### Scenario: A listing GitHub cannot answer

- **WHEN** a scan asks the lookup about schemas on the branch `stabel`, and GitHub answers that no such branch exists
- **THEN** the lookup's listing for schemas is unreached, carrying GitHub's words and naming `stabel`

### Requirement: The head's notes are its commit's message

The release SHALL carry, through the notes lookup `branch`, the head
commit's message whole as its notes, or that upstream wrote nothing
where the message is empty, read in the same answer as the head.

#### Scenario: A schema set's message

- **WHEN** the head of `stable` has the message `control-plane-v1.9.0 (archive sha256:dba0…)`
- **THEN** the release's notes through `branch` are that message whole
