---
number: 27
title: A bump in conflict takes the base's copy of each file it moved
status: proposed
date: 2026-12-23
decision-makers:
- the change a-bump-in-conflict-is-made-again-by-its-own-script's design
- its apply stage, which wrote it into `headwater_boomdrive::bump` and the
  kind `headwater/bump`
---

# A bump in conflict takes the base's copy of each file it moved

Status: proposed, until the user has seen it as a record. That a bump in
conflict is made again by its own script, to the version that its launch
names, with nothing committed moved onto another base, is the accepted
decision
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@1318b128211e`,
which binds D1, D4 and the merge of D5. The rest is the change's design's
own, so cheap to change: which files the base's copy replaces, what the bump
leaves to an agent, the exit 5 and the five submissions. The boomdrive
planner confirmed two of these on 2026-12-23: five submissions, and an agent
where a file that the bump moved also holds someone's repair. Nothing here
is proposed to Boom.

## Context and problem statement

Two tools that publish at one moment start two bumps of one repository. Both
change one lock file, so the second conflicts once the first has merged. The
kind named no conflict, and such a bump waited for a person. The script can
write a lock file again exactly, and an agent costs more.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The merge comes before the plan

`headwater bump` reads `FLUME_CONFLICT_REVISION`, the base's revision that
the merge queue tested against. `bump::take_in` merges it after the
parameters are read and before the checkout is, so the plan starts from the
base's pins. It refuses a value that is no full commit id, a checkout with
changes, and one in which a merge is under way, each at exit 2.

- Not taken: a flag beside the variable. The kind's command is one list of
  words, and a word cannot be absent on a first run.

### D2. The files that the bump moved are read from its commits

They are the files of each commit whose subject has the form
`<type>(deps): bump <name> from <pin> to <version>`, of those that descend
from the merge base, which is the base's revision last taken in. A move made
before that revision came in is not read, since it began from an older
base's copy. The merge holds
the base's copy of all of them, in conflict or not. git can merge
`flake.nix` cleanly and find only `flake.lock` in conflict. With the lock
alone taken back, the claim would be new and its pin old, and the move's
edit of the claim would match nothing.

- Not taken: the files of the dependency's declarations. They leave out each
  file that only the package manager writes.
- Not taken: only the files in conflict, for the reason above.
- Not taken: `git checkout --theirs` for all that conflicts. It drops a
  repair in a file that no move wrote.

### D3. A repair is found by content

The base's copy replaces a file whole. So a move's commit is the bump's own
only where the copy of each file that it began from is the one that an
earlier move left, or the one of the merge base: a move made on top of a
repair holds the repair in its own copy. And the head's copy must be the one
that the last move left, or the one of the merge base. Any other copy holds
a change that no move made, and the bump exits 5. A repair that was taken
back before the next move counts for nothing.

- Not taken: the base's copy whatever the file holds. A step by hand that an
  agent carried there can be lost with every check passing.
- Not taken: the head's copy alone, held to the last move's. It misses a
  repair that a later move was made on top of.

### D4. Whether the branch has a change of its own is Flume's to read

The bump exits 4 from its plan alone. Flume compares the files at the head
with those of the revision taken in: it submits an agent's repair, and ends
a branch that has none, however many commits it holds.

### D5. The merge, and what stops it

The bump checks D2 and D3 before it writes anything. It then runs `git merge
--no-ff --no-commit`, takes the base's copies and commits. Where another
file is in conflict, where the base holds a moved file no more, where git
cannot merge the revision, or where a git hook refuses the commit, it runs
`git merge --abort` on the merge that it began, names each file and why, and
exits 5. The agent of `fix` then finds the branch and the checkout as they
were.

### D6. Each commit is made at one place

`bump::commit` holds the one `git commit`, for a move and for the merge, and
reads the commit back for what a git hook changed. The merge's subject is
`chore(deps): take in 4f2a91c0b7de after a conflict`, with the files in its
body. It gives no `--no-verify`.

### D7. The kind sends a conflict to its script five times

In `headwater/bump@2`, `landing` takes a conflict to `move` while the place
was submitted at most five times, and to `fix` after that. `move` takes exit
5 to `fix`, and six failures on: one of its first run and one of each run
after a conflict. Five guards against a loop: each conflict means that
something else merged. The kind keeps its version, since no repository's
lock can name it yet.

- Not taken: a version 3 of the kind.
- Not taken: exit 5 to `carry`. Its prompt settles steps and moves, and
  `fix` holds the words for a conflict.

### Consequences

- Good: a conflict between two bumps costs a script's run, and no agent or
  person.
- Good: no repair of an agent is lost in it.
- Bad: a person's commit with the bump's own subject counts as a move, so
  what else it changed in a moved file is lost under the base's copy. The
  output names each file taken.
- Bad: where an agent resolved a merge to other than the base's copy, and a
  move followed, the next conflict goes to an agent too, a repair or not.
- Bad: where a move's notes name a step by hand, the bump made again exits 3
  and `carry` runs again, though the first agent settled the step.
