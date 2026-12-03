# deps-dev-lookup Specification

## Purpose
deps.dev as a release lookup (C.3): the versions and dates deps.dev holds
for an npm, PyPI, Cargo, Go, Maven, NuGet or RubyGems identity that no
package manager answers for, asked with no key.

## Requirements

### Requirement: deps.dev is asked by system and name alone

The lookup SHALL ask deps.dev, with no key and no credential, about each
identity it is given, naming only the identity's system and package name,
and SHALL answer for the Package URL types `npm`, `pypi`, `cargo`,
`golang`, `maven`, `nuget` and `gem` alone (37, 38, C.3).

#### Scenario: What deps.dev is asked

- **WHEN** the lookup is asked about `pkg:npm/%40babel/core`
- **THEN** its one request names the system `npm` and the package `@babel/core`, and carries nothing else of the repository

#### Scenario: A type deps.dev does not hold

- **WHEN** the lookup is asked about `pkg:github/jdx/mise`
- **THEN** that identity is unreached, saying deps.dev holds no such type, and nothing is sent

### Requirement: A version as deps.dev gives it

Each version SHALL be listed in its ecosystem's normal spelling, dated by
deps.dev's publish time, and linked to its page on deps.dev; deps.dev's
order and its default version SHALL decide nothing (6, 10, 43, C.1).

#### Scenario: Recorded versions of a Python package

- **WHEN** deps.dev's recorded answer for `pkg:pypi/fastapi` lists `0.115.4` published `2024-10-27T22:02:00Z`
- **THEN** the lookup lists `0.115.4` with that date, linked to `https://deps.dev/pypi/fastapi/0.115.4`

### Requirement: An unanswered request is unreached

A request deps.dev refuses, does not answer within the family's limit
for a try, or answers with no versions for the package SHALL make that
identity unreached with the reason, and every other identity SHALL be
answered (43, 64).

#### Scenario: A package deps.dev does not know

- **WHEN** deps.dev's recorded answer for `pkg:npm/left-padd` is `404 Not Found`
- **THEN** that identity is unreached, naming the status, and `pkg:npm/react` asked beside it is listed
