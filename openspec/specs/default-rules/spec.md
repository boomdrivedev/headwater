# default-rules Specification

## Purpose
The default rules of headwater's Boomdrive plugin: the rules, in weir's
policy format, that a drive's policy takes to send each release headwater
captures to the bump, to a person, or first of all where an advisory
names it (`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

## Requirements

### Requirement: The plugin holds its rules as a policy weir reads

The plugin SHALL hold `rules.toml`, a settings document whose
`[[rules]]` weir's policy crate reads with no refusal. Each rule that
launches a kind SHALL name the repository as `<repository>`, which a
drive's policy replaces with its own repository when it takes the rule.

#### Scenario: The rules read whole

- **WHEN** `plugins/boomdrive/rules.toml` is read through weir's policy crate
- **THEN** it reads as four rules, `release-advisory-bump`, `release-advisory`, `release-bump` and `release-to-a-person`, in that order, each launching rule naming the repository `<repository>`

### Requirement: Each rule matches headwater's captures alone

Each rule SHALL match a capture only where its source is `release`, so a
drive's other adapters' captures pass the rules by.

#### Scenario: A capture of another source

- **WHEN** a capture of source `meeting` holds the level `patch`
- **THEN** no rule of the plugin's matches it

### Requirement: A release an advisory names comes first

A release whose `advisories` names an advisory, neither `none` nor
`unread`, SHALL match one of the first two rules, at the priority
`high`, with no window: a patch or a minor SHALL launch
`headwater/bump`, and every other level SHALL go to a person.

#### Scenario: A patch an advisory names

- **WHEN** a capture of source `release` holds the level `patch` and the advisories `["GHSA-35jh-r3h4-6jhm"]`
- **THEN** the rule that matches first is `release-advisory-bump`, which launches `headwater/bump` at the priority `high`, with no window

#### Scenario: A major an advisory names

- **WHEN** a capture of source `release` holds the level `major` and the advisories `["GHSA-35jh-r3h4-6jhm"]`
- **THEN** the rule that matches first is `release-advisory`, a person's turn at the priority `high`

### Requirement: A patch or a minor goes to the bump, gathered once a day

A patch or a minor release that no advisory names SHALL launch
`headwater/bump` at the priority `low`, its items gathered by the window
`0 6 * * *`, once a day.

#### Scenario: A minor with no advisory

- **WHEN** a capture of source `release` holds the level `minor` and the advisories `none`
- **THEN** the rule that matches first is `release-bump`, which launches `headwater/bump` at the priority `low` with the window `0 6 * * *`

#### Scenario: Advisories that could not be read

- **WHEN** a capture of source `release` holds the level `patch` and the advisories `unread`
- **THEN** the rule that matches first is `release-bump`

### Requirement: Every other release goes to a person

A major, a prerelease or an undecided release that no advisory names
SHALL go to a person at the priority `normal`. A drive's policy SHALL be
able to send it to an agent's kind in place of a person by changing that
rule alone.

#### Scenario: A major with no advisory

- **WHEN** a capture of source `release` holds the level `major` and the advisories `none`
- **THEN** the rule that matches first is `release-to-a-person`, a person's turn at the priority `normal`

### Requirement: Every capture of headwater's matches one rule

For every level a capture can hold, `patch`, `minor`, `major`,
`prerelease` or `undecided`, and every form of its advisories, a list,
`none` or `unread`, one of the plugin's rules SHALL match, as one
test over every such pair shows
(`a-rule-over-every-input-is-one-property-test`).

#### Scenario: Every level and every advisories form

- **WHEN** a capture of source `release` holds each level with each form of advisories
- **THEN** a rule matches each one, and the rule that matches first launches `headwater/bump` only for a patch or a minor
