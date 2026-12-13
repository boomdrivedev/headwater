# lookup-binding Specification

## Purpose
Which release lookups a scan asks about each identity under the binding
(51, C.3): timber alone where the binding names it, else the package
manager of the identity's ecosystem or deps.dev, and GitHub's releases
where upstream is on GitHub.

## Requirements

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

### Requirement: A package manager first

An identity the binding does not name for timber SHALL be asked of its
ecosystem's package-manager lookup where that lookup is bound and runs:
`npm` for `pkg:npm`, `go` for `pkg:golang`, `python-index` for
`pkg:pypi`, `cargo-index` for `pkg:cargo`, and `mise` for every identity
a mise declaration names (51, 65, C.3).

#### Scenario: Four ecosystems

- **WHEN** a checkout declares `pkg:npm/react`, `pkg:pypi/fastapi`, `pkg:cargo/serde` and `pkg:golang/github.com/spf13/cobra`, and npm and Go run
- **THEN** each is asked of its own package-manager lookup, and deps.dev is asked about none

#### Scenario: timber named and not bound

- **WHEN** `[[timber]]` names `pkg:github/boomdrivedev/sluice`, `[binding] release_lookups` names `github-releases` and `mise`, and `mise.toml` names `"github:boomdrivedev/sluice" = "0.21.2"`
- **THEN** mise's probe runs, and sluice is asked of `mise` and `github-releases`

### Requirement: deps.dev where no package manager answers

An identity of a type deps.dev holds SHALL be asked of deps.dev, while
bound, only where no package-manager lookup answers for it, because none
is bound for its ecosystem or it does not run: its command is not found,
or its probe fails or is stopped. deps.dev SHALL be asked about no
identity a package manager answers for (39, C.3).

#### Scenario: No Go on the path

- **WHEN** a checkout declares `pkg:golang/github.com/spf13/cobra` and no `go` is found on the asker's path
- **THEN** cobra is asked of deps.dev, and the Go lookup is asked about nothing

### Requirement: GitHub's releases where upstream is on GitHub

A `pkg:github` identity, and an identity whose declaration states an
upstream repository on GitHub, SHALL be asked of the GitHub releases
lookup while it is bound, beside any package-manager lookup, and the
releases both list SHALL be one release carrying each account (39, 68,
C.3).

#### Scenario: A mise core tool

- **WHEN** mise.toml names `node = "22.11.0"`, and both mise and GitHub list `22.12.0`
- **THEN** `pkg:github/nodejs/node` is asked of `mise` and `github-releases`, and its release `22.12.0` carries both accounts

### Requirement: An identity no bound lookup answers for

An identity no bound release lookup answers for SHALL be asked of none,
and reported as known to no lookup (58).

#### Scenario: A container image

- **WHEN** a Dockerfile names `node:22.11.0`
- **THEN** `pkg:docker/library/node` is asked of no lookup and reported as known to no lookup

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
