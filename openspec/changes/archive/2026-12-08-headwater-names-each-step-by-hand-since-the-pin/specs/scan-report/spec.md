## ADDED Requirements

### Requirement: A release's notes name each step a host takes by hand

A release's notes SHALL name, as one step that a host takes by hand,
each list item under a heading `Moving a host`, whatever the heading's
level and case, up to the next heading. Each step SHALL be given as the
item writes it, read from the notes whole and never from a portion.
Notes with no such heading, notes upstream wrote nothing in, and a
release no notes lookup reads SHALL name no step (11, 12;
`each-release-names-each-tools-least-version`).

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
