---
number: 10
title: The check holds a timber pin to its channel's chain by version
status: proposed
date: 2026-12-12
decision-makers:
- the change each-pin-is-held-to-its-dependency-channel's design
- its apply stage, which wrote it into `headwater_lookups::timber` and `headwater_core::check`
---

# The check holds a timber pin to its channel's chain by version

Status: proposed, until the user has seen it as a record. That each pin
on a consumer's main is an artifact its dependency channel has held is
the accepted invariant `each-pin-on-main-is-on-its-dependency-channel`;
how `headwater check` tells that a timber channel held a pin is the
change's design's own (D2), made on the rules written, so cheap to
change. It is proposed to Boom as the decision
`headwater-check-holds-a-timber-pin-to-its-channels-chain-by-version`.

Record 0025 replaces where the versions are read from: the moves in
timber's answer to its question `versions`, in place of the chain in
timber's `status.json`, `read_chain` and D2's forms of a chain. That a pin
is held where its channel moved to its version, compared by the
dependency's version rules, and that what cannot be read is unreached,
stands.

## Context and problem statement

A pin of a dependency whose dependency channel is a `[[timber]]` entry
is a version in a lockfile, and the lock records a commit beside it
where it has one. timber's status, read from the host's serving process,
gives each channel's head and its whole chain of promotions, each with
the version and the index it moved the channel to, and no commit.
timber names one artifact for each version, held first by beta and then
by stable (`channel`). The invariant lets a pin stand that its channel
held and has since left.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. A version the head or a promotion of the chain moved the channel to

The channel held a version where its head, or a promotion of its chain,
moved it to that version. The pin is held where its version is one of
them, compared by the dependency's version rules, so `v0.31.2` and
`0.31.2` are one version. `headwater_lookups::timber::read_chain` reads
them from the same channel `read_head` finds, oldest first and each
once; an empty channel held none. With flume's `stable` promoted to
`0.31.0` and then `0.31.2`, a pin at `0.31.0` is held, and a pin at
`0.32.0`, which only `beta` held, is refused, naming the head `0.31.2`.

- Not taken: the lock's commit held to the commit of the tag of each
  version the chain names. timber's status names versions and indexes
  and no commits, and the check would ask GitHub for each tag.
- Not taken: the pin held to the head alone. The invariant lets a pin
  stand that its channel held and has since left.

### D2. A chain it cannot read is unreached

A refusal of the status, of its channels or of the channel's chain, a
chain that is not a list, and a promotion that names no version are each
unreached, with why, never an empty channel.

- Not taken: such a chain read as empty. A gate would refuse every pin
  of the channel for a reason the status never gave.

### Consequences

- Good: a pin that its channel held, whether the head or before it,
  passes, and one only another channel held fails, naming the head.
- Good: the check asks timber once for each channel, whatever the count
  of pins.
- Bad: the chain's JSON is read from timber's serialization, which only
  timber's `status.json` fixes; the recorded answer is timber's own
  document of a channel promoted twice.
