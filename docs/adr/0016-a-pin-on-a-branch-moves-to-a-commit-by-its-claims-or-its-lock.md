---
number: 16
title: A pin on a branch moves to a commit by its claims or its lock
status: proposed
date: 2026-12-13
decision-makers:
- the change a-branch-pin-moves-only-to-its-branchs-head's design
- its apply stage, which wrote it into `headwater_core::flake` and `headwater_core::devenv`
---

# A pin on a branch moves to a commit by its claims or its lock

Status: proposed, until the user has seen it as a record. That
`headwater bump` moves a pin only to its dependency channel's head is
the accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
how a flake or devenv input on a branch spells its move to the branch's
head is the change's design's own (D4), made on the rules written, so
cheap to change. It is proposed to Boom as the decision
`a-pin-on-a-branch-moves-to-a-commit-by-its-claims-or-its-lock`.

## Context and problem statement

A flake input pinned at a tag moves by a `sed` edit of its claims from
the ref the lock records to the release's tag, then `nix flake lock`
(record 0005). An input at a revision or on a branch spelled no move,
so the bump named it not moved. A consumer names a branch's commit in
its claims, as weir's `devenv.yaml` gives
`url: github:boomdrivedev/schemas/3713d313…`, or names the branch
itself and lets its lock hold the commit.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. By the claims where the input names a revision, by the lock where it names a ref

The move of an input whose pin is not a tag and whose lock records a
revision, to a commit of forty hexadecimal digits: where the input
names its revision, `says` ends with it, so the move edits each claim's
line from that revision to the commit, then locks with the profile's
lock (`nix flake lock`, or `devenv update <input>`); where it names a
ref or none, the move locks the one input anew, `nix flake update
<input>` or `devenv update <input>`. Any other version, a lock that
records no revision, and a revision with no claim spell no move. The
tag move stays as it is.

- Not taken: `nix flake lock --override-input <input> github:…/<sha>`.
  The lock's original then differs from `flake.nix`, and the next
  `nix flake lock` moves the input back.
- Not taken: edit a ref's claims to the commit. A consumer that names
  its branch in the URL would lose it.
- Not taken: read the `rev` of the lock's `original` for the revision
  to edit. `says` already holds it as written, as the tag move reads
  the ref.

### Consequences

- Good: a capture of a branch's head carries a move the bump can run,
  and the claims keep naming what the consumer wrote: a revision moves
  to a revision, a branch stays a branch.
- Bad: `nix flake update <input>` needs Nix 2.19 or later, and
  `devenv update <input>` a devenv on the path; a move that cannot start
  leaves the dependency not moved, with the output.
- Bad: a ref's head can move between the bump's ask and its lock; the
  bump then refuses the commit reached (record 0017).
