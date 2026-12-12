## ADDED Requirements

### Requirement: A dependency on a branch is asked of no release lookup

An identity whose dependency channel is a `[[git]]` entry SHALL be
asked of no release lookup, and SHALL be reported as known to no
lookup, since headwater moves its pin only to the branch's head and no
release lookup lists that head (58;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The schema sets on a branch

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` for the branch `stable`, and `flake.lock` locks the input `schemas` on GitHub
- **THEN** schemas is asked of no release lookup, GitHub's releases among them, and is reported as known to no lookup
