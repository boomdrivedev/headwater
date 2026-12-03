## MODIFIED Requirements

### Requirement: An unreached repository says why

Where `gh` gives no answer, every identity of that query SHALL be
unreached with the reason. Where GitHub answers but gives no releases for a
repository, that identity SHALL be unreached with GitHub's own message.
An identity that is not `pkg:github`, and whose declarations state no
upstream repository on GitHub, SHALL be unreached, saying so (43).

#### Scenario: A missing repository

- **WHEN** GitHub answers a query with an error for `acme/gone`
- **THEN** `acme/gone` is unreached with GitHub's words, and sluice in the same query is listed

#### Scenario: gh fails

- **WHEN** `gh` gives no answer for a query
- **THEN** every identity of that query is unreached with the reason

#### Scenario: An npm identity with no upstream

- **WHEN** the lookup is asked about `pkg:npm/react` with no upstream stated
- **THEN** that identity is unreached, saying it is neither on GitHub nor stated an upstream there, and nothing is sent for it

## ADDED Requirements

### Requirement: An upstream a declaration states on GitHub

For an identity that is not `pkg:github` but whose declaration states an
upstream repository on GitHub, the lookup SHALL list that repository's
releases under the identity, read by its tag scheme, and its query SHALL
name the repository alone (37, 40, 68, C.3, S11).

#### Scenario: A watch-list entry naming an npm package

- **WHEN** a watch-list entry names `purl = "pkg:npm/acme-cli"`, `upstream = "acme/cli"` and `tag_prefix = "cli-v"`, and `acme/cli` has the release `cli-v1.3.0`
- **THEN** `pkg:npm/acme-cli` lists `1.3.0`, linked to that release, and the query names `acme/cli` alone
