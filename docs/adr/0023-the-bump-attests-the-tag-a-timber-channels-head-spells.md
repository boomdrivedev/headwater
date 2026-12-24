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

Record 0024 replaces which version's tag that is: the version that the
bump moves to, one that its launch names and the timber channel holds, in
place of the channel's head. That the dependency's tag scheme spells the
tag, and that no other dependency is passed one, stands.

## Context and problem statement

describe-move (66) spells a flake or devenv input's move to a release at
a tag that a lookup attests (record 0005, its D3). `bump::plan` spelled
each move with no tag attested: the parameters carry `identity`,
`version` and `host-steps` alone, and the bump asks no release lookup.
So a flake input pinned at a tag, and a tool's archive input (record
0022), spelled no move in the bump, and the bump named its dependency
not moved. The timber lookup lists a channel's head at the tag the
dependency's tag scheme spells for its version (`timber.rs`,
`read_head`), and the bump asks a timber channel's head before it plans
a move and moves to that head, whichever release the parameters name.

## Considered options

1. For a dependency whose dependency channel is a `[[timber]]` entry,
   the tag `dependency.tag_scheme().tag_of(head)` of the channel's head;
   for any other, no tag.
2. A tag fact in the parameters, from the capture.
3. The scheme's tag of the release named, for every dependency.
4. The bump asks the GitHub releases lookup for the release's tags.

## Decision outcome

Option 1. `bump::plan` takes the heads that `bump::asks` had asked, and
reads the dependency's channel from
`reading.config.dependency_channel`. Where that is a timber channel
whose head is newer than the pin, the head is the version the move goes
to, and `describe_move` is passed the tag its scheme spells for it; no
other dependency is passed a tag. The timber lookup attests that same
tag for the channel's head, so the bump runs only a tag that the
channel's lookup attests. Where the head is the pin or older, the bump
moves nothing, so no pin goes back
(`no-pin-goes-back-with-a-channel-and-a-fix-goes-out-as-a-new-version`). A devenv input at a tag on a timber channel moves by the same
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
  dependency the parameters name: the command reads a parameters file
  and a checkout.

### Consequences

- Good: a flake input at a tag on a timber channel, and a tool's archive
  inputs with it, move to the channel's head in the bump, with no
  lookup asked but the channel.
- Bad: a flake input pinned at a tag on no timber channel still spells
  no move in the bump, since nothing attests its tag there, and the bump
  names its dependency not moved.
