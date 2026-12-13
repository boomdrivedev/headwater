---
number: 13
title: headwater offers and moves a pin only to its channel's head
status: proposed
date: 2026-12-12
decision-makers:
- the change each-pin-is-held-to-its-dependency-channel's design
- its apply stage, which wrote it into `headwater_boomdrive::bump`, `headwater bump` and `headwater::scan`
---

# headwater offers and moves a pin only to its channel's head

Status: proposed, until the user has seen it as a record. That
`headwater bump` moves a pin only to its dependency channel's head is
the accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
how the bump asks the head, and what a scan offers a dependency on a
branch, is the change's design's own (D5), made on the rules written, so
cheap to change. It is proposed to Boom as the decision
`headwater-offers-and-moves-a-pin-only-to-its-channels-head`.

## Context and problem statement

`headwater_boomdrive::bump::plan` is pure and reaches no lookup;
`bump::run` runs the plan's moves and commits them, and `main.rs` joins
them. A capture's release was the channel's head when the scan took it,
and a channel can move back after the capture. A scan asked a
dependency's package manager and GitHub's releases whatever its
dependency channel, so a capture could offer a dependency on a branch a
release no branch head names.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The bump asks the head before it moves

`bump::plan` gives the moves as it does with no channel. `main.rs` asks,
through `headwater_lookups::channels`, the head of the dependency
channel of each dependency the plan would move that has one, each
channel once, and passes the heads to `bump::hold_to_heads` before
`bump::run`. A move whose release is the head, a timber head's version
by the dependency's version rules or a branch's head commit, stands; any
other becomes one not moved, naming the head, or why the channel was not
reached, and the bump goes on with the next dependency. A met
dependency, and one with no dependency channel, is never asked about,
so a checkout that names no channel asks no lookup.

- Not taken: trust the capture's release, which the scan took from the
  head. A channel moved back after the capture would move the pin to a
  version its channel no longer offers.

### D2. A scan offers a dependency on a branch nothing

A scan asks no release lookup about a dependency whose dependency
channel is a branch, and reports it as known to no lookup, so no capture
offers it a release the bump would refuse.

- Not taken: ask a branch's dependency of its package manager and
  GitHub's releases, as before. Each release offered would be refused
  by the bump.

### Consequences

- Good: a pin moves only to an artifact its channel holds at the moment
  of the move.
- Good: the bump stays pure in its plan; the one ask of each channel's
  head stands beside it.
- Bad: a bump of a dependency on a timber channel needs the host's
  timber serving process, and names the dependency not moved where none
  answers.
- Bad: a dependency on a branch gets no capture; moving its pin to the
  branch's head waits on a later change.
