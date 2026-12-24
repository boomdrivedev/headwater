---
number: 17
title: The bump meets or moves a dependency on a branch by its commit
status: proposed
date: 2026-12-13
decision-makers:
- the change a-branch-pin-moves-only-to-its-branchs-head's design
- its apply stage, which wrote it into `headwater_boomdrive::bump`
---

# The bump meets or moves a dependency on a branch by its commit

Status: proposed, until the user has seen it as a record. That
`headwater bump` moves a pin only to its dependency channel's head is
the accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
how the bump meets, moves and holds a dependency on a branch is the
change's design's own (D5), made on the rules written, so cheap to
change. It is proposed to Boom as the decision
`the-bump-meets-or-moves-a-dependency-on-a-branch-by-its-commit`.

Record 0026 replaces one part of D1: where the branch's head is a commit
that the launch does not name, nothing is left to do for the dependency, and
it gives no failure.

## Context and problem statement

`bump::plan` spells each move from the checkout, and `bump::run` holds
the pin after the moves to the release by the dependency's version
rules. A dependency on a branch is pinned at the commit its locks
record, under no version rules (record 0015), and a flake or devenv
input on a branch spells its move to a commit (record 0016).
`bump::plan` does not move a dependency to a release that is not the
branch's head commit (record 0013).

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. Met by its commit, moved to the release, held to the release after

`bump::plan` takes each dependency's pin and rules from the reading. On
a branch, it meets a dependency whose commit is the release, and
otherwise moves it by its declarations' moves to that commit, with no
order asked, where that commit is the branch's head. After the moves, `carry` reads the
checkout again and takes the pin through the reading: only the release
itself stands. Any other commit leaves the dependency not moved, naming
the commit its locks record and the release, and `run` restores its
tracked files, as for any move that falls short.

- Not taken: let a later head after the moves stand. The bump moves
  only to the head it asked, and the next scan offers the later one.
- Not taken: move to the head the bump asks rather than the
  parameters' release. The plan already refuses a release that
  is not the head, and the commit names the release the place was
  launched for.

### Consequences

- Good: a bump moves a dependency on a branch exactly to the head its
  capture offered, and never commits another commit.
- Bad: a branch whose head moves between the bump's ask and its lock
  leaves the dependency not moved, until the next scan offers the
  later head.
