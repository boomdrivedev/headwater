## ADDED Requirements

### Requirement: An advisory naming a pin makes its dependency affected

Each dependency SHALL be reported affected where an advisory not
withdrawn names any of its declarations' pins, giving each advisory once
with the pins it names, its lookup and what the lookup gave of it; and
not affected only where every bound advisory lookup that knows it read
each of its known pins and none names one (18, 47).

#### Scenario: Two declarations, one pin named

- **WHEN** `pkg:npm/lodash` is declared at 4.17.20 and at 4.17.21, and OSV names GHSA-35jh-r3h4-6jhm for 4.17.20 alone
- **THEN** lodash is affected, giving GHSA-35jh-r3h4-6jhm once with the pins `["4.17.20"]`, its lookup `osv`, its alias, summary, severity and link

#### Scenario: No advisory names a pin

- **WHEN** `pkg:cargo/time` is declared at 0.3.36 and OSV names no advisory for it
- **THEN** its advisories are read and it is not affected

### Requirement: A withdrawn advisory affects nothing

An advisory its lookup gives as withdrawn SHALL be given among its
dependency's advisories with the time it was withdrawn, and SHALL make
the dependency neither affected nor named in its releases' facts, since
it no longer names the pin as unsafe (vocabulary: advisory).

#### Scenario: The one advisory withdrawn

- **WHEN** the one advisory OSV names for a dependency's pin was withdrawn on 2026-09-01
- **THEN** the dependency is not affected, the advisory is given with its withdrawn time, and its releases' facts name no advisory

### Requirement: Advisories that could not be read are never none

A dependency's advisories SHALL be unread, naming each reason, where an
advisory lookup that knows it was not reached; known to no lookup where
no bound advisory lookup knows its identity; and of unknown pin where no
declaration gives a known pin. In none of these SHALL it be reported not
affected (18).

#### Scenario: OSV unreached

- **WHEN** OSV is unreached for `pkg:npm/lodash` with `HTTP 503`
- **THEN** lodash's advisories are unread naming `osv: HTTP 503`, and the report says neither that it is affected nor that it is not

#### Scenario: A flake input

- **WHEN** a dependency is `pkg:github/boomdrivedev/sluice`, which no bound advisory lookup knows
- **THEN** its advisories are known to no lookup, and the report says neither that it is affected nor that it is not

#### Scenario: A branch pin

- **WHEN** a dependency OSV knows has one declaration, whose pin is unknown
- **THEN** its advisories are of unknown pin, and the report says neither that it is affected nor that it is not

### Requirement: Advisories stand apart from notes

A release's notes SHALL be given as upstream wrote them whatever
advisory they name or an advisory lookup gives, and no advisory SHALL be
read from notes, nor folded into them (11, 19).

#### Scenario: Notes that name a CVE

- **WHEN** a newer release's notes say `Fixes CVE-2021-23337`, and OSV names no advisory for the dependency's pin
- **THEN** the dependency is not affected, and the release's notes are given unchanged

### Requirement: The advisories fact

Each release's facts SHALL give `advisories` as the identities of the
advisories, not withdrawn, naming its dependency's pins; `none` where its
advisories were read and none names them; and `unread`, `known to no
lookup` or `pin unknown` where they could not be read, never a list of
no values (71).

#### Scenario: An affected dependency's release

- **WHEN** lodash is affected by GHSA-35jh-r3h4-6jhm and 4.17.21 is newer than its pin
- **THEN** 4.17.21's facts give the advisories `["GHSA-35jh-r3h4-6jhm"]`

#### Scenario: Advisories read, none naming the pin

- **WHEN** time's advisories are read and none names its pin, and a newer release is listed
- **THEN** that release's facts give the advisories `none`

### Requirement: The report names the advisory lookups it asked

A report's binding SHALL name each advisory lookup asked about at least
one identity, and no other (51).

#### Scenario: A flake alone

- **WHEN** a repository declares only `pkg:github` identities
- **THEN** its report's binding names no advisory lookup

#### Scenario: An npm package

- **WHEN** a repository declares `pkg:npm/lodash` at 4.17.20 and OSV is bound
- **THEN** its report's binding names the advisory lookup `osv`

## MODIFIED Requirements

### Requirement: Each dependency says how it was read

Each dependency SHALL be read where every lookup asked answered; unread,
with each lookup's reason, where a release lookup or advisory lookup
asked was not reached, its newer releases null only where no release
lookup listed it; and known to no lookup where no release lookup was
asked, its newer releases null. Every other dependency SHALL be reported
as usual (16, 55, 58, S3; vocabulary: unread).

#### Scenario: A lookup answering HTTP 502

- **WHEN** one dependency's lookup is unreached with `HTTP 502` and another's lists its releases
- **THEN** the first is unread naming `HTTP 502` with null newer releases, and the second is read with its newer releases

#### Scenario: An identity no lookup knows

- **WHEN** a dependency is asked of no lookup
- **THEN** it is known to no lookup, with null newer releases

#### Scenario: An unreached advisory lookup

- **WHEN** lodash's release lookup lists 4.17.21, newer than its pin 4.17.20, and OSV is unreached for it with `HTTP 503`
- **THEN** lodash is unread naming `osv: HTTP 503`, and its newer releases hold 4.17.21

### Requirement: A release's identity and its facts

Each release SHALL carry its identity, its dependency's Package URL with
its version, and its facts: the identity, its labels, its tier, the pin,
the version, the level, its date's day, the advisories naming its
dependency's pins, and the lookups that list it. Facts its upstream
states SHALL be given apart, by lookup (10, 53, 71, 72).

#### Scenario: The facts of one release

- **WHEN** `pkg:github/acme/ui`, labelled `ui` in the default tier and pinned at 1.0.0, lists 1.0.1 dated 2026-10-12
- **THEN** the release is `pkg:github/acme/ui@1.0.1`, with the facts identity, label `["ui"]`, tier `default`, pin `1.0.0`, version `1.0.1`, level `patch`, date `2026-10-12`, advisories `known to no lookup` and its lookup

## REMOVED Requirements

### Requirement: Advisories are unread

**Reason**: The OSV advisory lookup is bound, so a dependency's advisories
are read wherever a bound advisory lookup knows its identity and pin, and
are unread only where that lookup was not reached (18, C.5).

**Migration**: A program reads a dependency's `advisories.status`, now
`read`, `unread`, `known_to_no_lookup` or `pin_unknown`, with `affected`
and the advisories named where it is `read`; and a release's
`advisories` fact as the advisories' identities, `none`, `unread`,
`known to no lookup` or `pin unknown`.
