# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
