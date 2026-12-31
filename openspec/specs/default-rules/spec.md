# default-rules Specification

## Purpose
The default rules of headwater's Boomdrive plugin: the rules, in weir's
policy format, that a drive's policy takes to send each release headwater
captures to the bump, to a person, or first of all where it fixes an
advisory (`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

## Requirements

### Requirement: The plugin holds its rules as a policy weir reads

The plugin SHALL hold `rules.toml`, a settings document whose
`[[rules]]` weir's policy crate reads with no refusal. Each rule that
launches a kind SHALL name the repository as `<repository>`, which a
drive's policy replaces with its own repository when it takes the rule,
save `release-channel-bump`, which names none.

#### Scenario: The rules read whole

- **WHEN** `plugins/boomdrive/rules.toml` is read through weir's policy crate
- **THEN** it reads as five rules, `release-advisory-bump`, `release-advisory`, `release-channel-bump`, `release-bump` and `release-to-a-person`, in that order, `release-advisory-bump` and `release-bump` naming the repository `<repository>` and `release-channel-bump` naming none

### Requirement: Each rule matches headwater's captures alone

Each rule SHALL match a capture only where its source is `release`, so a
drive's other adapters' captures pass the rules by.

#### Scenario: A capture of another source

- **WHEN** a capture of source `meeting` holds the level `patch`
- **THEN** no rule of the plugin's matches it

### Requirement: A release that fixes an advisory comes first

A release whose `advisories` names an advisory, and is none of the words
`none`, `unread`, `known to no lookup` and `pin unknown`, SHALL match one
of the first two rules, at the priority `high`, with no window: a patch
or a minor SHALL launch `headwater/bump`, and every other level SHALL go
to a person.

#### Scenario: A patch that fixes an advisory

- **WHEN** a capture of source `release` holds the level `patch` and the advisories `["GHSA-35jh-r3h4-6jhm"]`
- **THEN** the rule that matches first is `release-advisory-bump`, which launches `headwater/bump` at the priority `high`, with no window

#### Scenario: A major that fixes an advisory

- **WHEN** a capture of source `release` holds the level `major` and the advisories `["GHSA-35jh-r3h4-6jhm"]`
- **THEN** the rule that matches first is `release-advisory`, a person's turn at the priority `high`

#### Scenario: A package no advisory lookup knows

- **WHEN** a capture of source `release` holds the level `patch`, the advisories `known to no lookup` and the lookup `github-releases`
- **THEN** the rule that matches first is `release-bump`

### Requirement: A patch or a minor goes to the bump, gathered once a day

A patch or a minor release that fixes no advisory, and that comes from
no timber channel, SHALL launch `headwater/bump` at the priority `low`,
its items gathered by the window `0 6 * * *`, once a day.

#### Scenario: A minor with no advisory

- **WHEN** a capture of source `release` holds the level `minor`, the advisories `none` and the lookup `npm`
- **THEN** the rule that matches first is `release-bump`, which launches `headwater/bump` at the priority `low` with the window `0 6 * * *`

#### Scenario: Advisories that could not be read

- **WHEN** a capture of source `release` holds the level `patch`, the advisories `unread` and the lookup `npm`
- **THEN** the rule that matches first is `release-bump`

### Requirement: Every other release goes to a person

A major, a prerelease or an undecided release that fixes no advisory
SHALL go to a person at the priority `normal`. A drive's policy SHALL be
able to send it to an agent's kind in place of a person by changing that
rule alone.

#### Scenario: A major with no advisory

- **WHEN** a capture of source `release` holds the level `major` and the advisories `none`
- **THEN** the rule that matches first is `release-to-a-person`, a person's turn at the priority `normal`

### Requirement: Every capture of headwater's matches one rule

For every level a capture can hold, `patch`, `minor`, `major`,
`prerelease` or `undecided`, every form of its advisories, a list or each
word that headwater gives where the release fixes none, and a
lookup that is timber or another, one of the plugin's rules SHALL match,
as one test over every such case shows. The test SHALL take the words
from the code that gives them
(`a-rule-over-every-input-is-one-property-test`).

#### Scenario: Every level and every advisories form

- **WHEN** a capture of source `release` holds each level with each form of advisories, from timber and from npm
- **THEN** a rule matches each one, and the rule that matches first launches `headwater/bump` only for a patch or a minor

#### Scenario: A new word

- **WHEN** headwater gives a new word where a release fixes no advisory, and the rules do not leave it out
- **THEN** the test fails until they do

### Requirement: A patch or a minor from a timber channel starts its bump at once

A patch or a minor release whose `lookup` names `timber`, and that fixes
no advisory, SHALL launch `headwater/bump` at the priority `normal`,
with no window and in no named repository, so its bump starts at once in
each repository its capture is offered to
(`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

#### Scenario: A minor from timber

- **WHEN** a capture of source `release` holds the level `minor`, the advisories `known to no lookup`, the lookup `timber` and `offered_to` `["boomdrivedev/boomdrive", "boomdrivedev/crew"]`
- **THEN** the rule that matches first is `release-channel-bump`, with no window, and its launch runs in `boomdrivedev/boomdrive` and `boomdrivedev/crew`

#### Scenario: A major from timber

- **WHEN** a capture of source `release` holds the level `major`, the advisories `none` and the lookup `timber`
- **THEN** the rule that matches first is `release-to-a-person`

#### Scenario: A patch from timber that fixes an advisory

- **WHEN** a capture of source `release` holds the level `patch`, the advisories `["GHSA-35jh-r3h4-6jhm"]` and the lookup `timber`
- **THEN** the rule that matches first is `release-advisory-bump`

### Requirement: Each rule's condition is under match

Each rule of the plugin SHALL hold its condition under the key `match`,
in the one form that weir's reader takes, and no rule SHALL hold `when`
(`every-condition-is-a-match-in-one-form`).

#### Scenario: The keys of each rule

- **WHEN** `plugins/boomdrive/rules.toml` is read as TOML
- **THEN** each of its five rules holds a table under `match`, and none holds a key `when`

#### Scenario: Several facts in one table

- **WHEN** `release-channel-bump` holds `match = { source = "release", level = ["patch", "minor"], lookup = "timber" }`, and a capture of source `release` holds the level `minor` and the lookup `npm`
- **THEN** the rule does not match it
