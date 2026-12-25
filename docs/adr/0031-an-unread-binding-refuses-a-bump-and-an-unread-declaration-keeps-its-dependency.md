---
number: 31
title: An unread binding refuses a bump, and an unread declaration keeps its dependency
status: proposed
date: 2026-12-25
decision-makers:
- the change headwaters-rules-take-match-and-a-unit-for-each-time's design
- its apply stage, which wrote it into `headwater_boomdrive::bump`
---

# An unread binding refuses a bump, and an unread declaration keeps its dependency

Status: proposed, until the user has seen it as a record. That the binding
alone refuses a bump, and that a declaration keeps only its own dependency, is
what the change was asked for. Which declarations may be a dependency's is its
design's own (its decision 8), so cheap to change. Nothing here is proposed to
Boom.

## Context and problem statement

A reading of a checkout passes over what it cannot read, and a scan reports
it. A bump that takes the same reading and looks at none of that goes wrong in
two ways. With a refused `.config/headwater.toml`, no dependency has a channel,
so it moves a tool to a version that its channel does not hold. With one of two
declarations unread, it moves the other alone.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. An unread binding refuses the whole bump, at exit 2

It ends as `headwater check` does on a refused binding, with the file, the
table and the key in its words. It asks no channel and moves nothing. The kind
`headwater/bump` takes that exit to an agent that stops short to the drive's
ops. The file is missing only where nothing stands at its path. A link to
nothing there, or at `.config`, is a file that cannot be read.

- Not taken: each dependency named not moved, at exit 1. The kind's agent
  would then move it by hand, past a channel that no one could read.

### D2. An unread declaration keeps the dependency that it may declare

An unread declaration may be a dependency's in three cases:

1. It is a whole file that can declare the dependency's Package URL type.
2. Its address names the dependency's repository.
3. Its address names no repository, or it gives none, and its entry has the
   dependency's name. Python's names are compared as Python does.

That dependency is not moved, with the place and the reason in its line, at
exit 1. Every other dependency of the bump goes on.

- Not taken: the whole bump refused. In a repository that declares its
  packages at `catalog:`, one such package would stop every other that the
  day's bump gathers.
- Not taken: any unread declaration, as `headwater check` fails for. One
  `FROM $BASE` would keep every dependency of its repository for good.
- Not taken: the other pins moved with nothing said. The dependency would be
  left at two versions.

### D3. Each other unread declaration is named

The three cases cannot tell an entry that holds a dependency under another
name. So the bump prints a line for each other unread declaration that can
declare the type of a dependency it was asked to move. The line changes no
exit.

### D4. A move that leaves something newly unread is no move

The reading after a dependency's moves is compared with the one before them.
Where it gives as unread what was read before, the files are restored. A file
or an entry with a name is compared by that name, and a line or a lock's node
by the count of its reason in its file.

- Not taken: the reading after the moves alone. An entry that was unread all
  along would undo every move.

### Consequences

- Good: no pin passes its channel because of a mistake in a settings file, and
  no second pin stays behind in silence.
- Good: one entry that headwater cannot read costs one dependency its script,
  and no other.
- Bad: one file that does not parse, such as a test's own, brings an agent to
  each bump of its ecosystem in that repository until it is mended.
- Bad: what the reading passes over with nothing said, such as a file with no
  rights, is still not named.
