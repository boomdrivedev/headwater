## ADDED Requirements

### Requirement: A dependency on a branch is pinned at its commit

A dependency whose dependency channel is a `[[git]]` entry SHALL be
pinned at the commit its declarations' locks record, where each records
one and they agree; and its pin SHALL be unknown, naming why, where a
declaration records none or two record different commits (3; `pin`;
`dependency-channel`).

#### Scenario: One commit in two locks

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` for `stable`, and `flake.lock` and `devenv.lock` each lock `schemas` at `3713d3138a934704e357f70c646e2c693f96c8ba`
- **THEN** schemas' pin is `3713d3138a934704e357f70c646e2c693f96c8ba`

#### Scenario: Two locks at two commits

- **WHEN** `flake.lock` locks `schemas` at `3713d3138a934704e357f70c646e2c693f96c8ba` and `devenv.lock` at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`
- **THEN** schemas' pin is unknown, naming both commits, and its newer releases are null

#### Scenario: A declaration that records no commit

- **WHEN** a `[[git]]` entry names a dependency for a branch, and one of its declarations records no revision
- **THEN** its pin is unknown, naming that declaration's location

### Requirement: A branch's head is the one release newer than its pin

A dependency on a branch SHALL be ordered by its branch: its head, where
it is not the pin, SHALL be its one newer release, at level undecided,
since a commit has no parts, carrying the steps its own notes name; and
where the head is the pin, nothing SHALL be newer (6, 70;
`headwater-offers-and-moves-a-pin-only-to-its-channels-head`).

#### Scenario: A pin behind the head

- **WHEN** schemas is pinned at `3713d3138a934704e357f70c646e2c693f96c8ba`, and the branch lookup lists `stable`'s head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, whose notes name no step
- **THEN** schemas' newer releases are `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` alone, at level undecided, its `host_steps` naming that release and no step, and none is given as undecided

#### Scenario: A pin at the head

- **WHEN** schemas is pinned at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and the branch lookup lists that commit as `stable`'s head
- **THEN** schemas' newer releases are an empty list

#### Scenario: A pin off the branch

- **WHEN** schemas is pinned at `9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5`, a commit only `beta` holds, and the branch lookup lists `stable`'s head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`
- **THEN** schemas' newer releases are `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` alone
