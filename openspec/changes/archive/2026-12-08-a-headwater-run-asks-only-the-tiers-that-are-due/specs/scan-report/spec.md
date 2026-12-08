## ADDED Requirements

### Requirement: Each lookup's answer gives its time

Each release lookup a dependency's report names SHALL give when the
answer it gives was asked. Where the lookup failed in this run and an
earlier answer is held, it SHALL give the failure with its reason and
time, and beside it the earlier answer's time and the number of
releases it listed (64, S15).

#### Scenario: Yesterday's answer beside today's failure

- **WHEN** npm listed three releases of `pkg:npm/lodash` at 2026-12-07T09:00:00Z, and is unreached for it with `HTTP 502` in a run asked at 2026-12-08T09:00:00Z
- **THEN** lodash's npm lookup is unreached with `HTTP 502` at 2026-12-08T09:00:00Z, and gives beside it the answer of 2026-12-07T09:00:00Z listing three releases

### Requirement: The report names its held state

A report SHALL name where its held state is kept, whether it was read,
and whether this run wrote it, with why where it was not read or not
written. A held state that could not be written SHALL never keep the
report from being given (28, 29, 30).

#### Scenario: A held state that cannot be written

- **WHEN** a run's lookups answer and its held state's directory cannot be written
- **THEN** the run gives its whole report, and the report says the held state was not written, naming why

## MODIFIED Requirements

### Requirement: Each dependency says how it was read

Each dependency SHALL be read where every lookup whose answer it gives
answered; unread, naming each unreached lookup's reason, where a release
or advisory lookup asked by this run was not reached, its newer releases
then those its release lookups listed, in this run or in their last
answer held, and null where none did; and known to no lookup where no
bound release lookup knows it, its newer releases null. Every other
dependency SHALL be reported as usual (16, 39, 55, 58, 64, S3).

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

#### Scenario: A lookup that answered yesterday and fails today

- **WHEN** npm listed 4.17.21 for lodash, pinned at 4.17.20, yesterday, and is unreached for it today with `HTTP 502`
- **THEN** lodash is unread naming `HTTP 502`, and its newer releases hold 4.17.21 from yesterday's answer (S15)

#### Scenario: A dependency of a tier not asked

- **WHEN** lodash's tier is not due, and npm's answer held for it lists 4.17.21, newer than its pin 4.17.20
- **THEN** lodash is read, its newer releases hold 4.17.21, and its npm lookup gives the held answer's time
