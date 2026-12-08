---
number: 7
title: The bump spells each move from the place's checkout and runs no text its parameters carry
status: proposed
date: 2026-12-08
decision-makers:
- the design of the change headwaters-plugin-carries-the-bump-kind, its decision D2
- that change's code stage
---

# The bump spells each move from the place's checkout and runs no text its parameters carry

Status: proposed, until the user has seen it as a record. The choice is
the design's (D2); its words here are the code stage's.

Deciders: the design of the OpenSpec change
`headwaters-plugin-carries-the-bump-kind`, decision D2. The change's code
stage, which writes it as a record.

Sources: boomdrivedev/blueprints `design/headwater/requirements.md`, its
clause 66 and its section 9; the claims
`headwaters-plugin-carries-the-whole-update-path-as-one-package` and
`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`
in Boom.

## Context and problem statement

The Boomdrive plugin carries the whole update path as one package: the
adapter, the kind `headwater/bump`, and the default rules
(`headwaters-plugin-carries-the-whole-update-path-as-one-package`). The
kind's first stage runs `headwater bump {{params}}` in a Flume place, on
the host, with the host user's environment. Its parameters are the facts
of each release that millpond's item holds, as millpond hands them to
`flume launch --params-file`. Each capture's facts carry `move`, the move
to the release that the declaration's ecosystem spells (66).

The parameters come from the drive's inbox, which syncs through the
cloud. Text in them is not a program that a host should run. The pin can
also move between the capture and the bump, and a move can name the pin,
as a flake input's edit names its ref. The checkout that the place holds
is the one that the move changes. And the place lands with no agent only
where every dependency moved and no release since its pin names a step
by hand
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`),
so what the bump runs decides what lands unseen.

## Considered options

1. Run the `move` fact through a shell, as the capture spelled it.
2. Spell the move from the checkout, and refuse it where it differs from
   the `move` fact.
3. Spell the move from the checkout, as the capture's `moves` does, and
   read the `move` fact as nothing.

## Decision outcome

Option 3. For each dependency, the bump finds it in the place's checkout
by its identity, and spells the move to its release from the checkout's
declarations with describe-move (66), each declaration's range mark read
by its version rules over its range. It never reads the `move` fact.

A release's `version` is refused unless it holds only ASCII letters,
digits, `.`, `+`, `-`, `_` and `~`. Each ecosystem's version grammar fits
in that alphabet, and a shell gives none of those characters a meaning
inside a word, and each move puts the version inside a word, never at
its start: `npm install react@19.0.0`, `go get <module>@v1.9.0`,
`mise use <tool>@<version>`. So a move that holds the version holds
nothing that the shell runs but headwater's own words.

Option 1 is not taken: it runs text from a synced store as a program on
the host. Option 2 is not taken: a pin moved since the capture changes a
flake input's move, so a sound move would be refused.

### Consequences

- The bump runs nothing on a host that headwater did not spell from the
  repository the place holds.
- A dependency the checkout declares nowhere, whose pin is unknown, whose
  release its version rules cannot order against its pin, or whose
  declaration spells no move is named as not moved, and the kind's agent
  stage takes it.
- A dependency the checkout already pins at its release or newer is met,
  so a later place of the same dependency moves only past the pin the
  checkout holds.
- headwater's rules are not written yet. When plan step H2 writes
  `docs/architecture/core.md`, its rule for the Boomdrive plugin cites
  this record.
