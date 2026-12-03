## MODIFIED Requirements

### Requirement: Newer by the version order alone

A report SHALL hold, for a dependency whose pin is known, every listed
release newer than the pin by the dependency's own version rules, newest
first, and none that is not newer; never ordering by date, spelling or a
lookup's listing order. A release whose order against the pin cannot be
decided SHALL be given apart as undecided, never left out (6, 7, 8, 45).

#### Scenario: Calendar versions

- **WHEN** a dependency whose tag scheme states no calendar version is pinned at `2026.9` and lists `2026.10`
- **THEN** no release is newer, and `2026.10` is given as undecided at level undecided

#### Scenario: PEP 440 releases

- **WHEN** `pkg:pypi/fastapi` is pinned at `0.115.0` and lists `0.115.0.post1`, `0.115.4` and `0.114.2`
- **THEN** the newer releases are `0.115.4` then `0.115.0.post1`, and `0.114.2` is not held

### Requirement: Each dependency says how it was read

Each dependency SHALL be read where every lookup asked answered; unread,
with each unreached lookup's reason, where a release lookup or advisory
lookup asked was not reached, its newer releases then those the release
lookups that listed it gave, and null where none listed it; and known to
no lookup where no release lookup was asked, its newer releases null.
Every other dependency SHALL be reported as usual (16, 39, 55, 58, S3;
vocabulary: unread).

#### Scenario: A lookup answering HTTP 502

- **WHEN** one dependency's lookup is unreached with `HTTP 502` and another's lists its releases
- **THEN** the first is unread naming `HTTP 502` with null newer releases, and the second is read with its newer releases

#### Scenario: A package manager unreached beside GitHub's releases

- **WHEN** a dependency pinned at `2.62.0` is asked of mise, which is unreached with mise's words, and of GitHub's releases, which list `2.63.0`
- **THEN** it is unread naming mise's words, and its newer releases hold `2.63.0`

#### Scenario: An identity no lookup knows

- **WHEN** a dependency is asked of no lookup
- **THEN** it is known to no lookup, with null newer releases

#### Scenario: An unreached advisory lookup

- **WHEN** lodash's release lookup lists 4.17.21, newer than its pin 4.17.20, and OSV is unreached for it with `HTTP 503`
- **THEN** lodash is unread naming `osv: HTTP 503`, and its newer releases hold 4.17.21

### Requirement: Every release has a level from the two versions alone

Each release SHALL carry a level against the pin, read by the
dependency's own version rules: prerelease for a prerelease; otherwise
major, minor or patch, the first of those parts in which it differs from
the pin, or patch where none does; undecided where its order against the
pin is undecided, where either version does not parse, or where its rules
give no such parts. No level SHALL be read from notes, a date or an
advisory (70, 73, S16).

#### Scenario: Notes that call a minor breaking

- **WHEN** a dependency pinned at 1.4.2 lists 1.4.3, and 1.5.0 whose notes say "BREAKING"
- **THEN** 1.5.0 is at level minor and 1.4.3 at level patch

#### Scenario: A calendar tag scheme

- **WHEN** a watch-list entry whose tag scheme says its versions are calendar versions is pinned at `2026.10.10` and lists `2026.11.9`
- **THEN** `2026.11.9` is newer, at level undecided

### Requirement: Range marks

Each release SHALL be marked, for each declaration of its dependency that
gives a range, inside or outside that range, read by the grammar of the
declaration's ecosystem, and the marks SHALL never leave a release out
(56, S13).

#### Scenario: A range admitting minors

- **WHEN** a dependency declared at 3.2.0 with range `^3.0` and at 3.1.0 with none lists 3.2.0 and 4.0.0
- **THEN** its pin is 3.1.0, both releases are held, 3.2.0 marked inside the range and 4.0.0 outside it

#### Scenario: A PEP 440 range

- **WHEN** `pkg:pypi/fastapi` is declared with `>=0.110,<0.116`, pinned at `0.115.0`, and lists `0.115.4` and `0.116.0`
- **THEN** `0.115.4` is marked inside the range and `0.116.0` outside it, and both are held
