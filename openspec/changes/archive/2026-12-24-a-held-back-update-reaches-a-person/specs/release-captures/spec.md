# Spec Delta

## MODIFIED Requirements

### Requirement: The raw material and the excerpt

Each capture SHALL write under the raw place, at its key, the notes whole
as `notes.md` where upstream wrote any, and the release as the report its
facts are stated from gives it as `release.json`. Unless held back, a
release with notes SHALL be its own excerpt: the notes, asserted by the
upstream, of kind `ask`, saying the release is out and what each of those
repositories pins, arguing with their declarations' places, each under its
repository; one with none SHALL carry none (11, 12).

#### Scenario: A patch release's excerpt

- **WHEN** sluice 0.97.5's notes are `## v0.97.5\r\n\r\n- a fix\r\n` and `boomdrivedev/flume` pins 0.97.2
- **THEN** `notes.md` holds those bytes, and the excerpt is of kind `ask`, asserted by `boomdrivedev/sluice`, saying `sluice 0.97.5 is released; boomdrivedev/flume pins 0.97.2.`, arguing with `boomdrivedev/flume/flake.lock#/nodes/sluice` and `boomdrivedev/flume/flake.nix:42`

#### Scenario: Two repositories in the excerpt

- **WHEN** sluice 0.97.5 has notes, `boomdrivedev/flume` pins 0.97.2 at `flake.nix:42`, and `boomdrivedev/crew` pins 0.97.4 at `flake.nix:30`, both taking it
- **THEN** the excerpt says `sluice 0.97.5 is released; boomdrivedev/flume pins 0.97.2, boomdrivedev/crew pins 0.97.4.`, arguing with `boomdrivedev/flume/flake.lock#/nodes/sluice`, `boomdrivedev/flume/flake.nix:42`, `boomdrivedev/crew/flake.lock#/nodes/sluice` and `boomdrivedev/crew/flake.nix:30`

### Requirement: A break makes the capture a major one

A capture's fact `level` SHALL be `major` where the report of any
repository that its facts are stated for names a break since that
repository's pin, whichever pin is oldest; else it SHALL be the level of
the one whose pin is oldest. A release offered held back SHALL be at
`undecided` all the same
(`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: A break under a minor number

- **WHEN** `acme/web-app` pins sluice at 0.97.2 on timber's `stable`, whose head is 0.98.0, and timber says that 0.97.5 holds a breaking change
- **THEN** the capture of 0.98.0 states the level `major`, and the plugin's rule that matches it first is `release-to-a-person`

#### Scenario: The oldest pin on no timber channel

- **WHEN** `acme/infra` pins sluice at 0.97.0 and names it on no channel, `acme/web-app` pins it at 0.97.2 on timber's `stable`, both take it, GitHub's releases and `stable` each list 0.98.0, and timber says that 0.98.0 holds a breaking change
- **THEN** the capture of 0.98.0 states the pin `0.97.0` and the level `major`

#### Scenario: A break in a repository that ignores the package

- **WHEN** `acme/web-app` pins sluice at 0.97.2 and ignores it, `acme/infra` pins it at 0.97.5 and takes it, both on `stable`, whose head is 0.97.6, and timber says that 0.97.5 alone holds a breaking change
- **THEN** the capture of 0.97.6 states the level `patch` and no `breaking-changes`

### Requirement: A run fails a package whose newer version it could not judge

A run's completion SHALL name as failed each package that is unread since a
lookup could not read whether a version since its pin holds a breaking
change, with the reason the report gives, at each run while that lasts.

#### Scenario: A followed repository with no checkout

- **WHEN** `acme/web-app` pins app at 0.97.2 on timber's `stable`, whose head is 0.98.0, and timber answers of 0.98.0 that no checkout on this host has named acme/app
- **THEN** a first run offers no 0.98.0, and the completion of each run fails app with a why that names 0.98.0 and those words

## ADDED Requirements

### Requirement: A security fix held back is offered at once

A run SHALL offer a held-back release at once where an advisory names the
pin of any repository that takes it. Advisories that could not be read
SHALL NOT count as one, nor as none: the offer then waits as any other, and
states them `unread` (43;
`a-version-that-timber-calls-breaking-is-offered-as-a-major-one`).

#### Scenario: An advisory names the pin

- **WHEN** `acme/web-app` pins app at 0.97.2, which GHSA-35jh-r3h4-6jhm names, and the first run that cannot read 0.98.0 captures
- **THEN** it offers 0.98.0 with the level `undecided` and the advisories `["GHSA-35jh-r3h4-6jhm"]`, and the default rule that matches it first is `release-advisory`, a person's turn at the priority `high`

#### Scenario: Advisories unread

- **WHEN** in the same case the advisory lookup is unreached
- **THEN** the first run offers no 0.98.0, and a run a day later offers it with the advisories `unread`

### Requirement: Any other release held back is offered a day later

A run SHALL offer any other held-back release once 24 hours have passed
since its `first_unread_at`, for the earliest of the repositories that take it, and
not before.

#### Scenario: A read that failed once

- **WHEN** a run cannot read 0.98.0 at 09:00, and the run at 10:00 reads it
- **THEN** neither run offers 0.98.0 held back, and the second offers it as what the versions say

#### Scenario: A day later

- **WHEN** no run has read 0.98.0 since 09:00 on 8 December, and no advisory names the pin
- **THEN** a run at 08:59 on 9 December offers no 0.98.0, and one at 09:00 offers it with the level `undecided`, which the default rule `release-to-a-person` matches first

#### Scenario: The first run was on another host

- **WHEN** a run on one host could not read 0.98.0 at 09:00 on 8 December, and the first run of another host cannot at 10:00 on 9 December
- **THEN** the second host's run offers 0.98.0

### Requirement: A release held back is offered once under its own key

The capture of a held-back release SHALL have the key of its ordinary
capture with `held-back` after it, whichever run, host or repository offers
it, so that it lands once for each version of each package, and the
ordinary capture still lands once the version is read (S6, 10).

#### Scenario: Two runs and two hosts

- **WHEN** 0.98.0 of sluice is held back, a day has passed, and two runs on two hosts capture
- **THEN** each offers `release/github/boomdrivedev/sluice/0.98.0/held-back`, and the pack finds no breach

#### Scenario: The version is then read

- **WHEN** the next run reads that 0.98.0 holds no breaking change
- **THEN** it offers `release/github/boomdrivedev/sluice/0.98.0` with the level `minor`, and nothing held back

#### Scenario: One repository past the version

- **WHEN** 0.97.5 cannot be read, `stable` is at 0.98.0, `acme/web-app` pins sluice at 0.97.2 and `acme/infra` at 0.97.5, and a day has passed
- **THEN** the run offers 0.98.0 to `acme/infra` under the ordinary key, and to `acme/web-app` under the key that ends in `held-back`

### Requirement: A release held back is offered to the repositories that take it

The capture of a held-back release SHALL state its facts as any capture
does, for the repositories whose report holds it back and whose `[updates]
ignore` does not name its identity, with no fact that marks it as held
back. Where none takes it, a run SHALL offer none.

#### Scenario: Two repositories hold it back

- **WHEN** `acme/web-app` pins sluice at 0.97.2 and `acme/infra` at 0.97.4, and 0.98.0 is held back for both
- **THEN** one capture states the pin `0.97.2` and `offered_to` `["acme/web-app", "acme/infra"]`

#### Scenario: No repository takes it

- **WHEN** the one repository that holds 0.98.0 back ignores sluice
- **THEN** no run offers 0.98.0 held back

### Requirement: The words of a release held back give the reason and two ways out

The excerpt of a held-back release SHALL be headwater's own words, of kind
`ask`, whether or not it has notes: the release, each repository's pin,
since when, each version that could not be read with why, and two ways out,
each with a command that runs as pasted. The first SHALL let timber read
the version, on the computer where headwater runs. The second SHALL be, for
each repository, the move of its pin.

#### Scenario: The two commands

- **WHEN** a flake of `acme/web-app` pins `github:acme/app` at the ref `v0.97.2`, claimed at `flake.nix:42`, and 0.98.0 is held back since timber has no checkout of acme/app
- **THEN** the excerpt gives timber's reason, `git clone https://github.com/acme/app && cd app && timber status --page`, and under `acme/web-app` the move that the ordinary capture of 0.98.0 carries

#### Scenario: A pin whose move no ecosystem spells

- **WHEN** a workflow of `acme/web-app` pins `acme/app` at `v0.97.2` at `.github/workflows/ci.yml:12`, and 0.98.0 is held back
- **THEN** the second way out says to write 0.98.0 in place of the pin, and gives `git grep -n -F -e 'v0.97.2' -- '.github/workflows/ci.yml'`

#### Scenario: No text of a lookup reaches a command

- **WHEN** a version, a pin or a place holds a quote, a space or `$(id)`
- **THEN** each command gives it as one quoted word, and runs nothing of it
