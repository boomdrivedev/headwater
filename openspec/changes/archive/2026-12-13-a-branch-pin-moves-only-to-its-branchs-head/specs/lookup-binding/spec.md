## RENAMED Requirements

- FROM: `### Requirement: A dependency on a branch is asked of no release lookup`
- TO: `### Requirement: A dependency on a branch is asked of the branch lookup alone`

## MODIFIED Requirements

### Requirement: The release lookups' names

A binding and a report SHALL name the release lookups `timber`,
`branch`, `github-releases`, `npm`, `go`, `mise`, `python-index`,
`cargo-index` and `deps-dev`. A binding that leaves them out SHALL bind
every one, and one that names any other SHALL be refused, naming it (51,
67, C.7).

#### Scenario: A binding of deps.dev alone

- **WHEN** `[binding] release_lookups` names `deps-dev` alone, and the checkout declares `pkg:npm/react`
- **THEN** react is asked of deps.dev, npm runs for no identity, and the report's release lookups are `deps-dev` alone

#### Scenario: A binding that leaves its lookups out

- **WHEN** `.config/headwater.toml` gives no `release_lookups`
- **THEN** the binding binds `branch` beside every other release lookup

### Requirement: A dependency on a branch is asked of the branch lookup alone

An identity whose dependency channel is a `[[git]]` entry SHALL be
asked of the branch lookup alone, where `branch` is bound, and of no
release lookup where it is not, then reported as known to no lookup,
since headwater moves its pin only to the branch's head and no other
release lookup lists that head (58;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The schema sets on a branch

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` for the branch `stable`, and `devenv.lock` locks the input `schemas` on GitHub
- **THEN** schemas is asked of the branch lookup alone, GitHub's releases not among them

#### Scenario: The branch lookup not bound

- **WHEN** the same entry stands, and `[binding] release_lookups` names `github-releases` alone
- **THEN** schemas is asked of no release lookup, and is reported as known to no lookup
