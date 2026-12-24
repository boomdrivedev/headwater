---
number: 13
title: headwater offers and moves a pin only to its channel's head
status: proposed
date: 2026-12-12
decision-makers:
- the change each-pin-is-held-to-its-dependency-channel's design
- its apply stage, which wrote it into `headwater_boomdrive::bump`, `headwater bump` and `headwater::scan`
- the change a-branch-pin-moves-only-to-its-branchs-head's design (D2), which wrote D2 into `headwater::scan` and `headwater_lookups::git`
---

# headwater offers and moves a pin only to its channel's head

Status: proposed, until the user has seen it as a record. That
`headwater bump` moves a pin only to its dependency channel's head is
the accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
how the bump asks the head is the change's design's own (D5), and what a
scan offers a dependency on a branch is the design's of the change
a-branch-pin-moves-only-to-its-branchs-head (D2), each made on the rules
written, so cheap to change. It is proposed to Boom as the decision
`headwater-offers-and-moves-a-pin-only-to-its-channels-head`.

Record 0024 replaces what D1 says of a timber channel: there a dependency
moves to the version its launch names, where the channel holds it, and one
at that version is not asked about. What D1 says of a branch stands, and
so does D2.

## Context and problem statement

`headwater_boomdrive::bump::plan` is pure and reaches no lookup;
`bump::run` runs the plan's moves and commits them, and `main.rs` joins
them. A capture's release was the channel's head when the scan took it,
and a channel can move on, or back, after the capture. A scan asked a
dependency's package manager and GitHub's releases whatever its
dependency channel, so a capture could offer a dependency on a branch a
release no branch head names.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The bump asks the head before it moves

`bump::asks` names the dependency channel of each dependency the
parameters name whose pin is known, a branch only where the pin is not
the commit named. `main.rs` asks the head of each, each channel once,
through `headwater_lookups::channels`, and passes the heads to
`bump::plan`. On a timber channel the head is where the dependency
moves, whichever release the parameters name, and one whose pin is the
head or newer is met. On a branch, a release that is not the head commit
is not moved, naming the head. Where the channel was not reached, the
dependency is not moved, saying why, unless it is at the release named
already, and the bump goes on with the next dependency. A dependency
with no dependency channel is never asked about, so a checkout that
names no channel asks no lookup.

- Not taken: trust the capture's release, which the scan took from the
  head. A channel moved back after the capture would move the pin to a
  version its channel no longer offers.

### D2. A scan asks the branch lookup alone, which lists the branch's head

A scan asks a dependency whose dependency channel is a branch of the
branch lookup alone, the release lookup `branch`, while the binding
binds it. The lookup lists the branch's head as the one release, read
from GitHub's one answer for the branch: at its commit in full, dated by
its committer date, linked to its commit's page, its notes its message
through the notes lookup `branch`. A binding that names its release
lookups without `branch` asks no release lookup about such a dependency,
which it reports as known to no lookup. So a capture offers a dependency
on a branch the branch's head alone, the one release the bump moves it
to.

- Not taken: ask a branch's dependency of its package manager and
  GitHub's releases. Each release offered would be refused by the bump.
- Not taken: list each commit from the pin to the head. The bump moves
  only to the head and would refuse each other one, and the lookup
  would need the pin.
- Not taken: bind the branch lookup by the `[[git]]` entry alone. A
  binding that names its release lookups means those alone, as it does
  for timber.

### Consequences

- Good: a pin moves only to an artifact its channel holds at the moment
  of the move.
- Good: the bump stays pure in its plan; the one ask of each channel's
  head stands beside it.
- Bad: a bump of a dependency on a timber channel needs the host's
  timber serving process, and names the dependency not moved where none
  answers.
- Good: a dependency on a branch gets one capture, of the branch's
  head.
- Bad: the head's message alone stands for the steps by hand since the
  pin; the commits between the pin and the head are not read.
