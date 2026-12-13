---
number: 15
title: A dependency on a branch is pinned at its commit and offered its head
status: proposed
date: 2026-12-13
decision-makers:
- the change a-branch-pin-moves-only-to-its-branchs-head's design
- its apply stage, which wrote it into `headwater_core::declaration`, `headwater_core::reading`, `headwater_core::report` and `headwater_core::held`
---

# A dependency on a branch is pinned at its commit and offered its head

Status: proposed, until the user has seen it as a record. That
`headwater bump` moves a pin only to its dependency channel's head is
the accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
which commit a dependency on a branch is pinned at, and how a report
orders its branch's head against it, is the change's design's own (D1,
D3), made on the rules written, so cheap to change. It is proposed to
Boom as the decision
`a-dependency-on-a-branch-is-pinned-at-its-commit-and-offered-its-head`.

## Context and problem statement

A declaration's pin is a version or unknown with why, and a flake or
devenv input at a revision or on a branch has an unknown pin, so a
report gave it no newer release. Each such declaration carries the
commit its lock records as its revision. The branch lookup lists a
branch's head as the one release, at its commit. No version rules order
two commits without asking GitHub, and a scan asks the head alone.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. A dependency on a branch is pinned at the commit its locks record

`Dependency::commit` gives the commit its declarations' locks record:
known where each declaration records one and all are alike; unknown,
naming why, where a declaration records none or two record different
commits. `Reading::pin` and `Reading::rules` give a dependency's pin
and version rules under the binding: a dependency on a branch takes its
commit and no version rules, under which two commits are the same where
spelled alike and undecided otherwise; any other dependency takes the
oldest of its declarations' pins and its ecosystem's rules. The report,
the held state and the bump read a pin and rules through the reading
alone, so a kept answer asked at another commit no longer stands, and
the tier is due again after a move.

- Not taken: version rules that order a branch's commits. No order of
  two commits holds without the branch, and no rules already say what
  is alike.
- Not taken: the oldest of two commits, as two versions take the
  oldest. Two commits cannot be ordered without asking GitHub, and the
  scan asks only the head.
- Not taken: give a declaration's own pin the commit. A declaration
  cannot know its channel, and its pin stays what its ecosystem says.

### D2. A branch's head is the one release newer than its pin

A report of a dependency on a branch whose pin is known holds each
listed release that is not the pin as newer, at level undecided, since a
commit has no parts. The branch lookup lists the head alone, so the head
is the one release newer, its steps by hand read from its own notes, as
a timber channel's head alone is. Where the head is the pin, nothing is
newer; where the pin is unknown, no newer release can be told.

- Not taken: offer the head only where GitHub's comparison finds the
  pin behind it. A pin off the branch is the pin the bump must bring
  back to the channel.
- Not taken: give the head as undecided. No capture is made of an
  undecided release, so nothing would offer the head.

### Consequences

- Good: the report, the held state and the bump never disagree about
  which commit a dependency on a branch is at.
- Good: a capture offers a dependency on a branch its head, whether the
  pin is behind it or off the branch.
- Bad: two locks that record two commits leave the pin unknown, and the
  report offers nothing until they agree.
