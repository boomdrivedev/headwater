# osv-advisory-lookup Specification

## Purpose
The OSV advisory lookup (C.5): every advisory OSV holds that names a
version a repository pins, read through OSV's batched query by Package
URL and version, each with its identity, its severity as the advisory
gives it and a link (47).

## Requirements

### Requirement: The identities OSV answers for

The lookup SHALL know an identity whose Package URL type is `npm`,
`pypi`, `cargo`, `golang`, `maven`, `nuget` or `gem`, the types whose
versions OSV matches, and no other, so it is never asked about an
identity of any other type, `pkg:github` among them (51, C.5).

#### Scenario: A flake input and an npm package

- **WHEN** a repository declares `pkg:npm/lodash` at 4.17.20 and `pkg:github/boomdrivedev/sluice` at 0.97.2
- **THEN** the lookup knows `pkg:npm/lodash` and does not know `pkg:github/boomdrivedev/sluice`

### Requirement: A thousand queries a request

The lookup SHALL ask OSV's batched query, `POST
https://api.osv.dev/v1/querybatch`, at most a thousand queries a request,
each naming one identity as its Package URL without a version and one
version, and nothing else of the repository. It SHALL send no credential
(37, 38, C.5).

#### Scenario: A thousand and one queries

- **WHEN** the lookup is asked about a thousand and one versions, and OSV names no advisory for any
- **THEN** it sends two batched requests, and reads each version with no advisory

#### Scenario: What a request names

- **WHEN** the lookup is asked about `pkg:npm/lodash` at 4.17.20
- **THEN** its batched request's body is `{"queries":[{"package":{"purl":"pkg:npm/lodash"},"version":"4.17.20"}]}`

### Requirement: Every page of a query

Where OSV answers a query with a page token, the lookup SHALL ask that
query again with the token until no token is given, and SHALL read the
advisories of every page as the query's. A query that runs past thirty
pages SHALL be unreached, saying so (47).

#### Scenario: A second page

- **WHEN** OSV answers lodash at 4.17.20 with one advisory and a page token, and the query asked again with that token with a second advisory and no token
- **THEN** lodash at 4.17.20 is read with both advisories

### Requirement: Each advisory read whole

The lookup SHALL read each advisory its queries name once, at `GET
https://api.osv.dev/v1/vulns/<id>`, and give it with its identity, its
aliases, its summary, its severity as the advisory gives it (each of its
severity entries' type and score, and its database's own severity word),
the time it was withdrawn where it was, and the link
`https://osv.dev/vulnerability/<id>`. It SHALL compute no score (11, 47).

#### Scenario: lodash at 4.17.20

- **WHEN** OSV names GHSA-35jh-r3h4-6jhm for `pkg:npm/lodash` at 4.17.20, an advisory whose alias is CVE-2021-23337, whose summary is `Command Injection in lodash` and whose database gives the severity `HIGH`
- **THEN** lodash at 4.17.20 is read with GHSA-35jh-r3h4-6jhm, its alias CVE-2021-23337, its summary, the database severity `HIGH` and the link `https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm`

#### Scenario: A CVSS vector

- **WHEN** OSV names RUSTSEC-2020-0071 for `pkg:cargo/time` at 0.1.0, an advisory whose one severity entry is of type `CVSS_V3` with the vector `CVSS:3.1/AV:L/AC:L/PR:N/UI:N/S:U/C:N/I:N/A:H`
- **THEN** the advisory is given with that entry's type and vector as OSV gives them, and no score of headwater's own

#### Scenario: One advisory named by two versions

- **WHEN** OSV names GHSA-35jh-r3h4-6jhm for lodash at 4.17.20 and at 4.17.19
- **THEN** the lookup reads GHSA-35jh-r3h4-6jhm once, and gives it for both versions

### Requirement: A version no advisory names

A query OSV answers with no advisory SHALL be read with none, never
unreached (47).

#### Scenario: No advisory

- **WHEN** OSV answers `pkg:cargo/time` at 0.3.36 with no advisory
- **THEN** `pkg:cargo/time` at 0.3.36 is read with no advisory

### Requirement: An unreached lookup says why

Where OSV gives no answer to a batched request within thirty seconds, or
one that does not read, every query of that request SHALL be unreached
with the reason. Where an advisory a query names cannot be read, that
query SHALL be unreached, naming the advisory and the reason (47).

#### Scenario: OSV answers HTTP 503

- **WHEN** OSV answers a batched request with HTTP 503
- **THEN** every version of that request is unreached, naming `HTTP 503`

#### Scenario: An advisory that cannot be read

- **WHEN** OSV names GHSA-35jh-r3h4-6jhm for lodash at 4.17.20 and RUSTSEC-2020-0071 for time at 0.1.0, and reading GHSA-35jh-r3h4-6jhm gives no answer
- **THEN** lodash at 4.17.20 is unreached naming GHSA-35jh-r3h4-6jhm and why, and time at 0.1.0 is read with RUSTSEC-2020-0071
