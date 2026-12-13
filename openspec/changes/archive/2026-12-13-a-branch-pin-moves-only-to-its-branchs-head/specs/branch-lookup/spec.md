## ADDED Requirements

### Requirement: The branch's head is its one release

As the release lookup `branch`, the lookup SHALL list one release for
each identity whose dependency channel is a branch: the branch's head.
Its version and its tag SHALL be the head's commit in full, its date the
commit's committer date, and its link the commit's page on GitHub. It
SHALL never be marked a prerelease or withdrawn
(`headwater-offers-and-moves-a-pin-only-to-its-channels-head`).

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
