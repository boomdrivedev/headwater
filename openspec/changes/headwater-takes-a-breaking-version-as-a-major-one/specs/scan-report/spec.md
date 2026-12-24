# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Every release has a level from the two versions alone`
- TO: `### Requirement: Every release has a level by the version rules`

## MODIFIED Requirements

### Requirement: Every release has a level by the version rules

Each release SHALL carry a level against the pin, read, save where a
version since the pin breaks something, by the dependency's version
rules: prerelease for a prerelease; otherwise major, minor or patch, the
first of those parts in which it differs from the pin, or patch where
none does; undecided where its order against the pin is, where either
version does not parse, or where its rules give no such parts. No level
SHALL be read from notes, a date or an advisory (70, 73, S16).

#### Scenario: Notes that call a minor breaking

- **WHEN** a dependency pinned at 1.4.2 lists 1.4.3, and 1.5.0 whose notes say "BREAKING"
- **THEN** 1.5.0 is at level minor and 1.4.3 at level patch

#### Scenario: A calendar tag scheme

- **WHEN** a watch-list entry whose tag scheme says its versions are calendar versions is pinned at `2026.10.10` and lists `2026.11.9`
- **THEN** `2026.11.9` is newer, at level undecided

## ADDED Requirements

### Requirement: A break since the pin makes a release a major one

A release newer than a known pin SHALL be at level major where a lookup
that lists it says that any version newer than the pin and not newer
than the release holds a breaking change, whatever part of the version
changed. Where no such version is said to, its level SHALL be the one by
the version rules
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
