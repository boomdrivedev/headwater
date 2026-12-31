# scan-report Specification

## Purpose
The report a scan derives from one reading and what the lookups answered:
each dependency in its tier, every release newer than its pin with its
level, notes and facts, and every dependency or declaration that could
not be read, with why. The derivation reaches no lookup and writes
nothing (32, 33, 35).

## Requirements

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

### Requirement: A newer prerelease is held only where asked for

A newer release that is a prerelease, by the lookup's own mark or else by
the version's grammar, SHALL be held only where the pin is a prerelease
or the dependency's tier asks for prereleases; the report SHALL count the
newer prereleases it leaves out (8, C.3).

#### Scenario: A release candidate

- **WHEN** a dependency pinned at 1.4.2 lists 2.0.0-rc.1 marked prerelease, in a tier that does not ask for prereleases
- **THEN** 2.0.0-rc.1 is not held, and one prerelease is counted as left out

#### Scenario: A tier that asks for prereleases

- **WHEN** the same dependency is named by a tier with `prereleases = true`
- **THEN** 2.0.0-rc.1 is held, first, at level prerelease

### Requirement: Every release has a level by the version rules

Each release SHALL carry a level against the pin, by the dependency's
version rules, save where a version since the pin breaks something or could
not be read: prerelease for a prerelease; otherwise major, minor or patch,
the first of those parts in which it differs from the pin, or patch where
none does; undecided where its order against the pin is, where either
version does not parse, or where its rules give no such parts. No level
SHALL be read from notes, a date or an advisory (70, 73, S16).

#### Scenario: Notes that call a minor breaking

- **WHEN** a dependency pinned at 1.4.2 lists 1.4.3, and 1.5.0 whose notes say "BREAKING"
- **THEN** 1.5.0 is at level minor and 1.4.3 at level patch

#### Scenario: A calendar tag scheme

- **WHEN** a watch-list entry whose tag scheme says its versions are calendar versions is pinned at `2026.10.10` and lists `2026.11.9`
- **THEN** `2026.11.9` is newer, at level undecided

### Requirement: An unknown pin is never nothing newer

Where a dependency's pin is unknown, its newer releases SHALL be null,
never an empty list, its pin SHALL say why it is unknown, and the newest
release listed that parses as a version SHALL be given apart (3).

#### Scenario: A branch pin

- **WHEN** nixpkgs is pinned to a branch and its lookup lists `25.5.0` among others
- **THEN** its newer releases are null, its pin names the branch, and its newest listed is 25.5.0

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

### Requirement: Unread declarations and unplaced dependencies

Every declaration that could not be read SHALL be in every report with its
location and reason. A dependency two tiers name alike SHALL be reported
apart from the tiers, unread, naming both tiers, and every other
dependency SHALL be reported in its tier with the tier's cadence (1, 13,
57, S14).

#### Scenario: Two tiers alike

- **WHEN** the tiers `a` and `b` both name one identity outright
- **THEN** that dependency is unplaced and unread naming `a and b`, and every other dependency is in its tier

### Requirement: Notes whole or a leading portion

Each release SHALL carry, for each notes lookup that answered, the notes
whole and unchanged, or the leading portion asked for in bytes, cut back
to the end of its last whole line, with the whole's size in bytes, its
SHA-256 and whether it is whole; that upstream wrote nothing; or that the
notes are unread, with the reason (11, 12, 46, 55, S7).

#### Scenario: Forty kibibytes of notes

- **WHEN** a release's notes run past 40 KiB and no portion is asked for
- **THEN** the report gives them whole and unchanged, marked whole

#### Scenario: A portion of a thousand bytes

- **WHEN** the same report is asked for 1000 bytes of notes
- **THEN** it gives a leading portion of at most 1000 bytes ending at a line's end, marked not whole, with the whole's size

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

### Requirement: A release's identity and its facts

Each release SHALL carry its identity, its dependency's Package URL with
its version, and its facts: the identity, its labels, its tier, the pin,
the version, the level, its date's day, the advisories it fixes, and the
lookups that list it. Facts its upstream
states SHALL be given apart, by lookup (10, 53, 71, 72).

#### Scenario: The facts of one release

- **WHEN** `pkg:github/acme/ui`, labelled `ui` in the default tier and pinned at 1.0.0, lists 1.0.1 dated 2026-10-12
- **THEN** the release is `pkg:github/acme/ui@1.0.1`, with the facts identity, label `["ui"]`, tier `default`, pin `1.0.0`, version `1.0.1`, level `patch`, date `2026-10-12`, advisories `known to no lookup` and its lookup

### Requirement: A release several lookups list is one release

Releases several lookups list at one version SHALL be one release carrying
each lookup's account of it, its tag, date, link and withdrawn mark, and
its prerelease mark SHALL be set where any lookup marks it (39).

#### Scenario: One lookup's account

- **WHEN** timber alone lists sluice 0.22.0
- **THEN** the release's accounts name `timber` alone

### Requirement: One form, derived the same way every time

A report SHALL name the tree of the headwater that derived it, the
repository state, when it was asked, the dependency descriptions and
lookups it bound, and SHALL be the same, field for field, for the same
reading, answers and options (32, 35).

#### Scenario: Derived twice

- **WHEN** one reading and one set of answers are derived twice with the same options
- **THEN** the two reports are equal

#### Scenario: The tree that derived it

- **WHEN** `headwater scan --json` reads a checkout
- **THEN** the report's `headwater` is the tree id that the same program's `headwater --version` names, and no version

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
advisories it fixes: those not withdrawn that name a pin of its dependency
that it would replace, and name the release neither themselves nor by an
alias; `none` where it fixes none; and `unread`, `known to no lookup` or
`pin unknown` where that could not be read, never a list of no values (71).

#### Scenario: An affected dependency's release

- **WHEN** lodash is affected by GHSA-35jh-r3h4-6jhm, and 4.17.21, which that advisory does not name, is newer than its pin
- **THEN** 4.17.21's facts give the advisories `["GHSA-35jh-r3h4-6jhm"]`

#### Scenario: A release the advisory still names

- **WHEN** GHSA-35jh-r3h4-6jhm names lodash's pin 4.17.20 and the newer 4.17.21, and does not name 4.17.22
- **THEN** 4.17.21's facts give the advisories `none`, and 4.17.22's `["GHSA-35jh-r3h4-6jhm"]`

#### Scenario: A release named by another database's advisory

- **WHEN** GHSA-35jh-r3h4-6jhm names lodash's pin, and an advisory with the same alias, CVE-2021-23337, names 4.17.21
- **THEN** 4.17.21's facts give the advisories `none`

#### Scenario: The release's advisories unread

- **WHEN** GHSA-35jh-r3h4-6jhm names lodash's pin, and OSV is unreached about 4.17.21 with `HTTP 503`
- **THEN** 4.17.21's facts give the advisories `unread`, and lodash is affected and is unread naming `osv: HTTP 503`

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

### Requirement: A release's notes name each step a host takes by hand

A release's notes SHALL name, as one step that a host takes by hand,
each list item under a heading `Moving a host`, whatever the heading's
level and case, up to the next heading. Each step SHALL be given as the
item writes it, read from the notes whole and never from a portion.
Notes with no such heading, notes upstream wrote nothing in, and a
release no notes lookup reads SHALL name no step (11, 12;
`each-release-names-each-tools-version-range`).

#### Scenario: The family's section with one step

- **WHEN** sluice 0.97.5's notes hold `### Moving a host`, then `- Move queue.toml to sluice.toml on each host. ([1a2b3c4](https://github.com/boomdrivedev/sluice/commit/1a2b3c4))`, then `### Tools`
- **THEN** 0.97.5's notes name the one step `Move queue.toml to sluice.toml on each host. ([1a2b3c4](https://github.com/boomdrivedev/sluice/commit/1a2b3c4))`

#### Scenario: A section that says no step is taken

- **WHEN** sluice 0.98.0's notes hold `### Moving a host`, then `A host takes no step by hand to move to this release.`
- **THEN** 0.98.0's notes name no step

#### Scenario: The section past a portion

- **WHEN** a report is asked for 1000 bytes of notes, and a release's `Moving a host` section lies past them
- **THEN** the release's notes are given as a portion, and its step is still named

### Requirement: Each newer release carries the steps since the pin

Each release newer than its dependency's pin SHALL carry `host_steps`:
each release a lookup lists newer than the pin and not newer than it
by the version order (6), whether or not the report holds it, and each
step their notes name, oldest first, with its release and notes lookup.
The steps SHALL stand apart from its facts and upstream's (71, 72;
`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).

#### Scenario: A step named by a release before the newest

- **WHEN** a flake pins sluice at 0.97.2, 0.97.5's notes name one step, and 0.98.0's say that a host takes no step by hand
- **THEN** 0.98.0's `host_steps` names the releases 0.97.5 and 0.98.0, 0.97.5's names 0.97.5 alone, each carries that step named by 0.97.5 through `github-release`, and neither release's facts name it

#### Scenario: Every release since the pin names none

- **WHEN** a flake pins sluice at 0.97.2, and neither 0.97.5's notes nor 0.98.0's name a step
- **THEN** 0.97.5 and 0.98.0 each carry no step

#### Scenario: A prerelease the report leaves out

- **WHEN** a dependency is pinned at 1.0.0 in a tier that asks for no prereleases, 1.1.0-rc.1's notes name one step, and 1.1.0's name none
- **THEN** the report holds 1.1.0 alone, and 1.1.0 carries the step named by 1.1.0-rc.1

#### Scenario: A release in no span

- **WHEN** a release's order against its dependency's pin is undecided
- **THEN** it is given apart, carrying no `host_steps`, and no newer release carries a step its notes name

### Requirement: Unread notes in the span are never no step

A release newer than its dependency's pin SHALL carry, in its
`host_steps`, each release from the pin up to it whose notes a notes
lookup could not read, with that lookup and the reason, and SHALL still
be reported (55).

#### Scenario: An earlier release's notes unread

- **WHEN** a flake pins sluice at 0.97.2, 0.97.5's notes are unread with `HTTP 502`, and 0.98.0's name no step
- **THEN** 0.98.0 carries 0.97.5's notes as unread through `github-release` with `HTTP 502`, and is reported with its own notes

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

A report SHALL name where its held state is kept, the drive, the store
and the repository it is kept for, whether it was read, and whether this
run wrote it, with why where it was not read or not written. A held
state that could not be written SHALL never keep the report from being
given (28, 29, 30, C.6).

#### Scenario: A held state that cannot be written

- **WHEN** a run's lookups answer and its store's folder cannot be written
- **THEN** the run gives its whole report, and the report says the held state was not written, naming why

#### Scenario: The drive and its store

- **WHEN** a scan of a checkout whose clone's `origin` is `https://github.com/boomdrivedev/headwater` runs with the drive `local`
- **THEN** the report names the drive `local`, the store `headwater_local` and the repository `boomdrivedev/headwater`, read and written

### Requirement: A dependency on a branch is pinned at its commit

A dependency whose dependency channel is a `[[git]]` entry SHALL be
pinned at the commit its declarations' locks record, where each records
one and they agree; and its pin SHALL be unknown, naming why, where a
declaration records none or two record different commits (3; `pin`;
`dependency-channel`).

#### Scenario: One commit in two locks

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` for `stable`, and `flake.lock` and `devenv.lock` each lock `schemas` at `3713d3138a934704e357f70c646e2c693f96c8ba`
- **THEN** schemas' pin is `3713d3138a934704e357f70c646e2c693f96c8ba`

#### Scenario: Two locks at two commits

- **WHEN** `flake.lock` locks `schemas` at `3713d3138a934704e357f70c646e2c693f96c8ba` and `devenv.lock` at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`
- **THEN** schemas' pin is unknown, naming both commits, and its newer releases are null

#### Scenario: A declaration that records no commit

- **WHEN** a `[[git]]` entry names a dependency for a branch, and one of its declarations records no revision
- **THEN** its pin is unknown, naming that declaration's location

### Requirement: A branch's head is the one release newer than its pin

A dependency on a branch SHALL be ordered by its branch: its head, where
it is not the pin, SHALL be its one newer release, at level undecided,
since a commit has no parts, carrying the steps its own notes name; and
where the head is the pin, nothing SHALL be newer (6, 70;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A pin behind the head

- **WHEN** schemas is pinned at `3713d3138a934704e357f70c646e2c693f96c8ba`, and the branch lookup lists `stable`'s head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, whose notes name no step
- **THEN** schemas' newer releases are `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` alone, at level undecided, its `host_steps` naming that release and no step, and none is given as undecided

#### Scenario: A pin at the head

- **WHEN** schemas is pinned at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and the branch lookup lists that commit as `stable`'s head
- **THEN** schemas' newer releases are an empty list

#### Scenario: A pin off the branch

- **WHEN** schemas is pinned at `9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5`, a commit only `beta` holds, and the branch lookup lists `stable`'s head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`
- **THEN** schemas' newer releases are `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` alone

### Requirement: A dependency the repository ignores is reported whole

Each dependency SHALL say whether `[updates] ignore` names it, as
`ignored`, true or false. A dependency `ignore` names SHALL be reported
as every other is, with every release newer than its pin, its
advisories and its tier, since the pin alone decides what is new (9,
35; `a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when`).

#### Scenario: An ignored package with a newer release

- **WHEN** `[updates] ignore` names `pkg:npm/left-pad`, pinned at `1.2.0`, and npm lists `1.3.0`
- **THEN** the report holds `pkg:npm/left-pad` marked `ignored` true, with `1.3.0` newer

#### Scenario: A package no entry names

- **WHEN** `[updates] ignore` names `pkg:npm/left-pad`, and `pkg:npm/lodash` is declared
- **THEN** `pkg:npm/lodash` is marked `ignored` false

### Requirement: A break since the pin makes a release a major one

Save for one held back, a release newer than a known pin SHALL be at level
major where a lookup that lists it says that any version newer than the pin
and not newer than the release holds a breaking change, whatever part of
the version changed. Where no such version is said to, its level SHALL be
the one by the version rules
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: A break under a minor number

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.98.0, and says that 0.98.0 holds a breaking change
- **THEN** 0.98.0 is at level major

#### Scenario: A break in a version between

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.97.6, and says that 0.97.5 holds a breaking change and that 0.97.6 holds none
- **THEN** 0.97.6 is at level major

#### Scenario: A break the pin is past

- **WHEN** sluice is pinned at 0.97.5 in the same case
- **THEN** 0.97.6 is at level patch

#### Scenario: No version says

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.98.0, and says of no version whether it breaks something
- **THEN** 0.98.0 is at level minor

#### Scenario: A major number with no break

- **WHEN** a dependency pinned at 1.4.2 lists 2.0.0, and timber says that no version since 1.4.2 holds a breaking change
- **THEN** 2.0.0 is at level major

#### Scenario: A prerelease that breaks something

- **WHEN** sluice is pinned at 0.98.0-pre.1, timber lists 0.98.0-pre.2, and says that it holds a breaking change
- **THEN** 0.98.0-pre.2 is at level major, and is still marked a prerelease

### Requirement: Each newer release names each break since the pin

Each release newer than its dependency's pin SHALL carry `breaking_changes`: each
version that makes it a major one so, oldest first, with each line of
that version's notes that says what broke and the notes lookup that gave
them, and none where no version does. They SHALL stand apart from its
facts and upstream's (71, 72).

#### Scenario: Two breaks since the pin

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.98.0, and says that 0.97.5 and 0.98.0 each hold a breaking change, each with one line in its notes that says what broke
- **THEN** 0.98.0's `breaking_changes` gives 0.97.5 with its line, then 0.98.0 with its line, each through the notes lookup `timber`, and neither is in its facts

#### Scenario: No break

- **WHEN** no version since the pin is said to break something
- **THEN** the release's `breaking_changes` is an empty list

### Requirement: The notes' lines that say what broke

A version's notes SHALL say what broke by each list item under a heading
`Breaking changes`, whatever the heading's level and case, up to the next
heading, and by each other list item that holds git-cliff's mark
`[**breaking**]`. Each SHALL be given once, as the item writes it, read
from the notes whole and never from a portion. They SHALL be read only
of a version that a lookup says breaks something.

#### Scenario: A section of breaking changes

- **WHEN** sluice 0.98.0 is said to break something, and its notes hold `### Breaking changes`, then `- **queue**: Rename queue.toml to sluice.toml`, then `### Features`, then `- **queue**: Add a pool`
- **THEN** 0.98.0's one line is `**queue**: Rename queue.toml to sluice.toml`

#### Scenario: git-cliff's own template

- **WHEN** acme's 0.3.0 is said to break something, and its notes hold `### Features`, then `- *(api)* [**breaking**] Drop the v1 call`, then `- Add a v3 call`
- **THEN** 0.3.0's one line is `*(api)* [**breaking**] Drop the v1 call`

#### Scenario: The section past a portion

- **WHEN** a report is asked for 1000 bytes of notes, and the section `Breaking changes` lies past them
- **THEN** the notes are given as a portion, and the line is still given

### Requirement: A break with no line is still said

A version said to break something SHALL be in `breaking_changes` where its notes
hold no line that says what broke, with no line, and where its notes
could not be read, with the reason, and the release SHALL be a major one
all the same (55).

#### Scenario: Notes unread

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.98.0, says that 0.97.5 holds a breaking change, and gives 0.97.5's notes as unreadable with `no checkout on this host has named boomdrivedev/sluice`
- **THEN** 0.98.0 is at level major, and its `breaking_changes` gives 0.97.5 as unread with that reason

#### Scenario: Notes that name no break

- **WHEN** timber says that 0.98.0 holds a breaking change, and its notes hold no such section and no such mark
- **THEN** 0.98.0's `breaking_changes` gives 0.98.0 with no line

### Requirement: A version since the pin that could not be read holds the release back

Where a lookup could not read whether a version newer than the pin and not
newer than a release it lists holds a breaking change, the dependency SHALL
be unread, the lookup's last answer standing as for one that was not
reached. The reason SHALL name the release, each such version and each
distinct reason once, and SHALL say that the pin can be moved by hand (43,
64). Such a version at or before the pin, or newer than the release, SHALL
change nothing.

#### Scenario: A version between that could not be read

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.98.0, and could not read of 0.97.5, with `the store did not answer`
- **THEN** sluice is unread, naming 0.98.0, 0.97.5 and `the store did not answer`, and the report offers no 0.98.0

#### Scenario: An old version that could not be read

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.98.0, says that it holds no breaking change, and could not read of 0.90.0
- **THEN** sluice is read, and 0.98.0 is at level minor

#### Scenario: No version could be read

- **WHEN** timber lists 0.98.0 and answers of 0.97.5 and 0.98.0 that no checkout on this host has named acme/app
- **THEN** the one reason names both versions, and gives those words once

### Requirement: A release held back is given apart

Where a release is held back since a version after the pin could not be
read, its dependency SHALL give it as `held_back`, apart from the newer
releases: the release at level undecided, whatever part of the version
changed and whatever another version breaks, the lookup, and each version
that could not be read with its reason. It SHALL be null where nothing is
held back, or the last answer held gives the release as newer (43, 64;
`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: A version between that could not be read

- **WHEN** sluice is pinned at 0.97.2, timber lists 0.98.0, and could not read of 0.97.5, with `the store did not answer`
- **THEN** sluice is unread, no newer release is given, and its `held_back` gives 0.98.0 at level undecided, `timber`, and 0.97.5 with `the store did not answer`

#### Scenario: Another version is known to break something

- **WHEN** in the same case timber says that 0.97.6 holds a breaking change
- **THEN** `held_back` gives 0.98.0 at level undecided, with 0.97.6 in its breaking changes

#### Scenario: The last answer gave the release

- **WHEN** timber answered an hour ago that 0.98.0 holds no breaking change, and cannot read of it now
- **THEN** 0.98.0 is among sluice's newer releases, at level minor, and `held_back` is null

#### Scenario: Every version is read

- **WHEN** timber lists 0.98.0 and says that no version since the pin holds a breaking change
- **THEN** `held_back` is null

### Requirement: A report leaves out a held-back release as it does any other

`held_back` SHALL be null for a release that an acknowledgement leaves out,
and for a prerelease that neither the pin nor the tier asks for (21, 33).

#### Scenario: A dismissed release

- **WHEN** 0.98.0 is held back for sluice, and a person dismissed 0.98.0
- **THEN** sluice is unread with the reason, and its `held_back` is null

#### Scenario: A prerelease not asked for

- **WHEN** sluice is pinned at 0.97.2, its tier takes no prerelease, and timber lists 0.98.0-pre.1 and cannot read of it
- **THEN** `held_back` is null

### Requirement: A release held back says since when

`held_back` SHALL give, as `first_unread_at`, the earliest time at which a
run of the drive, on any host and for any repository, could not read one of
the versions it names, passing over each such run that a later answer followed.
An answer follows it where it was asked at a pin older than the version and
lists a release at or past it. Where the store cannot be read, or holds no
such run, `first_unread_at` SHALL be this run's time
(`a-recorded-time-is-rfc-3339-in-a-field-named-at`).

#### Scenario: The first run was another repository's

- **WHEN** a run for `acme/infra` on another host could not read sluice 0.97.5 at 09:00, and a run for `acme/web-app` cannot at 15:00
- **THEN** `acme/web-app`'s report gives `first_unread_at` 09:00

#### Scenario: The version was read between

- **WHEN** a run could not read 0.97.5 on 1 December, the next one read it, and a run on 20 December cannot
- **THEN** `first_unread_at` is the time of the run on 20 December

#### Scenario: The channel moved on

- **WHEN** 0.97.5 could not be read at 09:00 with `stable` at 0.98.0, and cannot at 15:00 with `stable` at 0.99.0
- **THEN** `held_back` gives 0.99.0, `first_unread_at` 09:00

#### Scenario: Another failure between

- **WHEN** a run could not read 0.97.5 at 09:00, a run at 10:00 found nothing answering at timber's address, and a run at 15:00 cannot read 0.97.5
- **THEN** `first_unread_at` is 09:00

#### Scenario: A store that cannot be read

- **WHEN** a run at 15:00 cannot read 0.97.5, and cannot read the store
- **THEN** `first_unread_at` is 15:00

### Requirement: A tier's cadence in JSON is a number of seconds

A scan's JSON SHALL give each tier's cadence as `cadence_seconds`, a
whole number of seconds, and SHALL give no field `cadence`. The text of
a scan SHALL give the cadence as the tiers declaration spells it
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: A cadence of a day

- **WHEN** the tier `favorites` gives the cadence `1d`, and `headwater scan --json` runs
- **THEN** the tier's `cadence_seconds` is 86400, and the tier holds no `cadence`

#### Scenario: No cadence given

- **WHEN** a repository holds no `.config/headwater.toml`, and `headwater scan --json` runs
- **THEN** the tier `default` gives `cadence_seconds` 604800

#### Scenario: The same tier as text

- **WHEN** the tier `favorites` gives the cadence `90m`, and `headwater scan` runs
- **THEN** the tier's line holds `cadence 90m`

### Requirement: A newer release names each file that is not there yet

A newer release SHALL give, as `missing_files`, each file of it that an
archive input of the repository would name and that was not shown to be
there when the run asked, with its `address` and the `reason`. The list
SHALL be empty where the run asked for none, and the release SHALL stay
among the newer ones.

#### Scenario: One file of two

- **WHEN** a flake takes two files of cli at `v1.2.3`, `stable` moved to 1.3.0 two minutes ago, and at `v1.3.0` the file for `x86_64-linux` answers 200 and the one for `aarch64-darwin` 404
- **THEN** the newer release 1.3.0 gives `missing_files` `[{"address": "https://github.com/acme/cli/releases/download/v1.3.0/cli-aarch64-darwin.tar.gz", "reason": "HTTP 404"}]`

#### Scenario: A file that could not be asked for

- **WHEN** in the same case the file for `aarch64-darwin` answers 503
- **THEN** `missing_files` names that file with the reason `HTTP 503`
