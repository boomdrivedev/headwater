---
number: 23
title: The bump attests the tag a timber channel's head spells
status: proposed
date: 2026-12-16
decision-makers:
- the change headwater-moves-a-tools-archive-inputs-with-its-source's design
- its apply stage, which wrote it into `headwater_boomdrive::bump`
---

# The bump attests the tag a timber channel's head spells

Status: proposed, until the user has seen it as a record. That
`headwater bump` moves each pin to its dependency channel's head is the
accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`,
and that a tool's archives move with the tag of its modules and plugins
is the accepted invariant `the-flakes-set-is-each-tool-at-a-release-tag`.
Which tag the bump takes as attested is the change's design's own (D5),
made on the rules written, so cheap to change. It is proposed to Boom
as the decision `the-bump-attests-the-tag-a-timber-channels-head-spells`.

## Context and problem statement

describe-move (66) spells a flake or devenv input's move to a release at
a tag that a lookup attests (record 0005, its D3). `bump::plan` spelled
each move with no tag attested: the parameters carry `identity`,
`version` and `host-steps` alone, and the bump asks no release lookup.
So a flake input pinned at a tag, and a tool's archive input (record
0022), spelled no move in the bump, and the bump named its dependency
not moved. The timber lookup lists a channel's head at the tag the
dependency's tag scheme spells for its version (`timber.rs`,
`read_head`), and `bump::hold_to_heads` stands a move of a dependency
on a channel only once the channel's head is the release.

## Considered options

1. For a dependency whose dependency channel is a `[[timber]]` entry,
   the tag `dependency.tag_scheme().tag_of(version)`; for any other, no
   tag.
2. A tag fact in the parameters, from the capture.
3. The scheme's tag for every dependency.
4. The bump asks the GitHub releases lookup for the release's tags.

## Decision outcome

Option 1. `bump::plan` reads the dependency's channel from
`reading.config.dependency_channel`, and passes `describe_move` the tag
its scheme spells for the release where the channel is a timber
channel, and none otherwise. The timber lookup attests that same tag for
the channel's head, and `hold_to_heads` stands the move only once the
head is the release, so the bump runs only a tag the release's lookup
attests. A devenv input at a tag on a timber channel moves by the same
rule. So flume's source input and each of its archive inputs, held to
`stable`, move together from `v0.56.0` to `v0.57.0` once `stable`'s head
is 0.57.0, in one commit.

- Not taken: option 2. The bump reads `identity`, `version` and
  `host-steps` alone and runs no text the parameters carry
  (`headwaters-plugin-carries-the-whole-update-path-as-one-package`).
- Not taken: option 3, record 0005's B. On GitHub, a release tagged
  `0.98.0` under an input pinned at `v0.97.2` would move to `v0.98.0`, a
  tag that does not exist.
- Not taken: option 4. The bump reaches no lookup but the channel of a
  dependency it is about to move: the command reads a parameters file
  and a checkout.

### Consequences

- Good: a flake input at a tag on a timber channel, and a tool's archive
  inputs with it, move to the channel's head in the bump, with no
  lookup asked but the channel.
- Bad: a flake input pinned at a tag on no timber channel still spells
  no move in the bump, since nothing attests its tag there, and the bump
  names its dependency not moved.
