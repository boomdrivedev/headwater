## MODIFIED Requirements

### Requirement: The facts travel in the offer

Each capture SHALL carry the release's facts as the report gives them,
and the facts its upstream states, each under its name prefixed
`upstream-` (71, 72; weir C.9).

#### Scenario: A level in the facts

- **WHEN** sluice 0.97.5 is captured against a pin of 0.97.2
- **THEN** its facts hold the level `patch` and the identity `pkg:github/boomdrivedev/sluice`

#### Scenario: Advisories in the facts

- **WHEN** lodash 4.17.21 is captured against a pin of 4.17.20 that GHSA-35jh-r3h4-6jhm names
- **THEN** its facts hold the advisories `["GHSA-35jh-r3h4-6jhm"]`, and the pack finds no breach

#### Scenario: No advisory names the pin

- **WHEN** a release is captured whose dependency's advisories were read and name none of its pins
- **THEN** its facts hold the advisories `none`, never a list of no values, and the pack finds no breach

### Requirement: The completion names what could not be listed

A run SHALL end with one completion counting every capture and failure,
whose failures name each unread declaration by its location, each unread
dependency by its identity, and each release that could not be captured,
as one with no date, each with why. Its lines SHALL pass weir's
conformance pack's adapter checks (1; millpond C.1).

#### Scenario: A tarball input and an unreached lookup

- **WHEN** a flake's `rex` input is a tarball and flume's lookup is unreached, beside two newer releases of sluice
- **THEN** the completion lists four, failing `flake.lock#/nodes/rex` and `pkg:github/boomdrivedev/flume`, and the pack finds no breach

#### Scenario: A repository no lookup is asked about

- **WHEN** the binary captures a checkout whose one input is a tarball
- **THEN** it prints one line, a completion naming `type tarball`, which passes the pack, and reaches no network

#### Scenario: An unreached advisory lookup

- **WHEN** OSV is unreached for lodash with `HTTP 503`, and its release lookup lists 4.17.21, newer than its pin 4.17.20
- **THEN** the run captures lodash 4.17.21 with the advisories `unread`, and the completion fails `pkg:npm/lodash` naming `osv: HTTP 503`
