# tiers-declaration Specification

## Purpose
The tiers declaration, `.config/headwater.toml` (C.7): each tier's
cadence, the identities it names outright or by a prefix and whether it
asks for prereleases; the default tier's cadence; and the binding, the
release lookups named and the identities the timber lookup answers for
with the channel each reads (41, 67).

## Requirements

### Requirement: The default tier

A repository with no `.config/headwater.toml` SHALL have the default tier
alone, named `default`, with a cadence of `7d`, and SHALL bind every
profile that recognises one of its declarations. A file's `[default]`
table SHALL set the default tier's cadence (51, C.7).

#### Scenario: No file

- **WHEN** a repository holds no `.config/headwater.toml`
- **THEN** every dependency is placed in the tier `default`, whose cadence is `7d`

### Requirement: The file is refused where it misnames

The file SHALL be refused, with why, where it does not parse, holds a key
it does not define, leaves out a `[[timber]]` entry's `channel` or a
`[[git]]` entry's `branch`, names a tier `default`, names an identity
that is not a Package URL without a version, names one identity outright
in two `[[timber]]` or `[[git]]` entries or gives one prefix in two, or
gives a cadence that is not a whole number and one unit, or is under an
hour (C.1, C.7; `dependency-channel`).

#### Scenario: An identity with a version

- **WHEN** a tier names the identity `pkg:github/acme/ui@1.0.0`
- **THEN** the file is refused, saying it is not a Package URL without a version

#### Scenario: A cadence in words

- **WHEN** the tier `favorites` gives the cadence `weekly`
- **THEN** the file is refused, naming `[tiers.favorites]` and `cadence`, and saying that `weekly` is not a whole number and one unit

#### Scenario: One producer named on two channels

- **WHEN** a `[[timber]]` entry and a `[[git]]` entry each name `pkg:github/boomdrivedev/schemas` outright
- **THEN** the file is refused, naming `pkg:github/boomdrivedev/schemas` and saying two entries name it

#### Scenario: A branch left out

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` and gives no `branch`
- **THEN** the file is refused, saying the entry gives no `branch`

### Requirement: Outright before a prefix

A tier that names an identity outright SHALL place it ahead of one that
names it by a prefix, and a dependency no tier names SHALL be placed in
the default tier (13, 57).

#### Scenario: Outright and prefix

- **WHEN** the tier `family` names the prefix `pkg:github/boomdrivedev/` and the tier `favorites` names `pkg:github/boomdrivedev/sluice` outright
- **THEN** sluice is placed in `favorites`, flume in `family`, and nixpkgs in `default`

### Requirement: Two tiers alike place nothing

Where two tiers name one identity alike, both outright or both by a
prefix, the declaration SHALL place it in neither and SHALL give both
tiers' names (57).

#### Scenario: Two tiers outright

- **WHEN** the tiers `twin` and `other-twin` each name `pkg:github/max-sixty/worktrunk` outright
- **THEN** worktrunk is placed in no tier, and both names are given

### Requirement: The binding names the release lookups

`[binding] release_lookups` SHALL name the release lookups bound; where it
is absent every release lookup is bound. `[[timber]]` entries SHALL name,
outright or by a prefix, the identities the timber lookup answers for,
each with its `channel` and, where the publishing repository publishes
more than one component, its `component`; an outright entry SHALL win
over a prefix (51, 57, 67, C.3, C.7).

#### Scenario: A timber entry by prefix

- **WHEN** a `[[timber]]` entry names the prefix `pkg:github/boomdrivedev/` and the channel `stable`
- **THEN** the timber binding for `pkg:github/boomdrivedev/sluice` reads the channel `stable`

### Requirement: The binding names the advisory lookups

`[binding] advisory_lookups` SHALL name the advisory lookups bound. Where
it is absent, every advisory lookup that knows one of the repository's
identities SHALL be bound; where it names none, no advisory lookup SHALL
be bound (51, 67, C.7).

#### Scenario: No advisory lookups named

- **WHEN** `.config/headwater.toml` holds no `advisory_lookups`
- **THEN** the binding binds the advisory lookup `osv`

#### Scenario: An empty list

- **WHEN** `[binding] advisory_lookups = []`
- **THEN** the binding binds no advisory lookup

### Requirement: The binding names the dependency descriptions

`[binding] dependency_descriptions` SHALL name the dependency descriptions
bound, by the names `nix-flake`, `devenv`, `npm`, `python`, `cargo`,
`go`, `mise`, `github-actions`, `container-images` and `watch-list`;
where it is absent, every description that recognises a file the
checkout tracks is bound. A name that is none of these SHALL refuse the
file, read as no file with the reason naming it (51, 67, C.7).

#### Scenario: Two descriptions named

- **WHEN** `[binding] dependency_descriptions` names `npm` and `watch-list`
- **THEN** the npm and watch-list descriptions are bound, and no other is read

#### Scenario: A misspelt description

- **WHEN** `[binding] dependency_descriptions` names `npn`
- **THEN** the tiers declaration is unread, its reason naming `npn`, and the checkout is read as if no `.config/headwater.toml` stood

#### Scenario: The devenv description named

- **WHEN** `[binding] dependency_descriptions` names `devenv` alone
- **THEN** the devenv description is bound, and no other is read

### Requirement: A cadence is a whole number and one unit

Each cadence, the default tier's among them, SHALL be a text that holds
a whole number and one unit, `s`, `m`, `h`, `d` or `w`, for seconds,
minutes, hours, days or weeks, and SHALL be read as that long a time. A
day is 24 hours. The least cadence SHALL be one hour, and there SHALL be
no greatest (C.7; vocabulary: cadence;
`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Three spellings

- **WHEN** the tiers `hourly`, `favorites` and `slow` give the cadences `12h`, `1d` and `2w`
- **THEN** they are read as twelve hours, one day and fourteen days

#### Scenario: Minutes and seconds

- **WHEN** two tiers give the cadences `90m` and `3600s`
- **THEN** they are read as ninety minutes and one hour

### Requirement: A git entry names a branch

`[[git]]` entries SHALL name, outright by `identities` or by
`prefixes`, the identities whose dependency channel is a branch of their
repository on GitHub, each with its `branch` (`dependency-channel`;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The schema sets on stable

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` with the branch `stable`
- **THEN** the dependency channel of `pkg:github/boomdrivedev/schemas` is its branch `stable`

### Requirement: Each identity's dependency channel is its closest entry

An identity's dependency channel SHALL be the `[[timber]]` or `[[git]]`
entry that names it outright, else the one whose prefix of it is
longest; an identity no entry names SHALL have none
(`dependency-channel`).

#### Scenario: A branch outright beside a timber prefix

- **WHEN** a `[[timber]]` entry names the prefix `pkg:github/boomdrivedev/` for `stable`, and a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` outright for the branch `stable`
- **THEN** schemas' dependency channel is the branch `stable`, flume's is timber's `stable`, and lodash has none

#### Scenario: The longer prefix

- **WHEN** a `[[timber]]` entry names the prefix `pkg:github/boomdrivedev/` for `stable`, and another names `pkg:github/boomdrivedev/crew` for `beta`
- **THEN** crew's dependency channel is timber's `beta`, and flume's is timber's `stable`

### Requirement: Updates ignore names what the repository takes no update of

`[updates] ignore` SHALL name the identities the repository takes no
update of: an entry that is a Package URL without a version names that
identity outright, and an entry ending in `/` names each identity it
begins. An identity no entry names SHALL be taken, and a file with no
`[updates]` table takes every identity (C.7;
`a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when`).

#### Scenario: One package outright

- **WHEN** `[updates] ignore` is `["pkg:npm/left-pad"]`
- **THEN** `pkg:npm/left-pad` is ignored, and `pkg:npm/left-pad-plus` and `pkg:npm/lodash` are taken

#### Scenario: A prefix

- **WHEN** `[updates] ignore` is `["pkg:github/acme/"]`
- **THEN** `pkg:github/acme/ui` and `pkg:github/acme/infra` are ignored, and `pkg:github/acmecorp/ui` is taken

#### Scenario: No updates table

- **WHEN** the file holds no `[updates]` table
- **THEN** every identity is taken

### Requirement: An ignore entry of no form refuses the file

The file SHALL be refused, naming the entry, where `[updates] ignore`
gives an entry that is neither a Package URL without a version nor a
prefix ending in `/` that begins `pkg:` and a type, or where `[updates]`
holds a key other than `ignore` (C.1, C.7).

#### Scenario: An ignore entry of no form

- **WHEN** `[updates] ignore` is `["left-pad"]`
- **THEN** the file is refused, naming `left-pad` and saying it is neither a Package URL without a version nor a prefix ending in `/`

#### Scenario: An ignore entry with a version

- **WHEN** `[updates] ignore` is `["pkg:npm/left-pad@1.3.0"]`
- **THEN** the file is refused, naming `pkg:npm/left-pad@1.3.0`

#### Scenario: An unknown key under updates

- **WHEN** the `[updates]` table holds `allow = ["pkg:npm/lodash"]`
- **THEN** the file is refused, naming `allow`

### Requirement: An entry gives the type of the commits that move its pins

A `[[timber]]` or `[[git]]` entry MAY hold `commit`, the type of the
commit that moves a pin of a dependency whose dependency channel it is:
`fix`, `feat` or `chore`. It SHALL be `chore` where the entry holds none
and for a dependency no entry names
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: A flake that carries flume to others

- **WHEN** a `[[timber]]` entry names the prefix `pkg:github/boomdrivedev/` with no `commit`, and another names `pkg:github/boomdrivedev/flume` outright with `commit = "fix"`
- **THEN** the type is `fix` for flume, `chore` for sluice and `chore` for lodash, which no entry names

#### Scenario: A branch's entry

- **WHEN** a `[[git]]` entry names `pkg:github/boomdrivedev/schemas` for `stable` with `commit = "feat"`
- **THEN** the type is `feat` for schemas

### Requirement: A commit type of no form refuses the file

The file SHALL be refused, naming the value and the three types, where
an entry's `commit` is none of `fix`, `feat` and `chore` (C.1, C.7).

#### Scenario: Another type

- **WHEN** a `[[timber]]` entry gives `commit = "docs"`
- **THEN** the file is refused, naming `docs`, `fix`, `feat` and `chore`

#### Scenario: Another type in a branch's entry

- **WHEN** a `[[git]]` entry gives `commit = "fix!"`
- **THEN** the file is refused, naming `fix!`, `fix`, `feat` and `chore`

### Requirement: A cadence's refusal says what to write

The refusal of a cadence SHALL name the file, the table and the key,
`cadence`, and SHALL say what is wrong with the value and what to write
in its place. For a cadence under the least, it SHALL name the least
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: Several parts

- **WHEN** the tier `slow` gives the cadence `1d12h`
- **THEN** the file is refused, naming `[tiers.slow]` and `cadence`, and saying to write `36h`

#### Scenario: A bare number

- **WHEN** `[default]` gives `cadence = 7`
- **THEN** the file is refused, naming `[default]` and `cadence`, saying that `7` has no unit, and giving `7d` in quotes among what to write

#### Scenario: Under the least

- **WHEN** the tier `favorites` gives the cadence `30m`
- **THEN** the file is refused, naming the least time, `1h`

#### Scenario: Neither a text nor a number

- **WHEN** the tier `favorites` gives `cadence = true`
- **THEN** the file is refused, naming `[tiers.favorites]` and `cadence`, and saying to write a length of time in quotes, such as `"1d"`
