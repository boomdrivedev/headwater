---
number: 31
title: A bump is refused where what it rests on is unread
status: proposed
date: 2026-12-25
decision-makers:
- the change headwaters-rules-take-match-and-a-unit-for-each-time's design
- its apply stage, which wrote it into `headwater_boomdrive::bump::read`
---

# A bump is refused where what it rests on is unread

Status: proposed, until the user has seen it as a record. That a bump refuses
a binding that it cannot read, and each declaration that it rests on, is what
the change was asked for. Which declarations those are is its design's own (its
decision 8), so cheap to change. Nothing here is proposed to Boom.

## Context and problem statement

A reading of a checkout passes over what it cannot read, and a scan reports
it. The bump took the same reading and looked at none of that. With a refused
`.config/headwater.toml`, no dependency had a channel, so the bump moved a tool
to a version that its channel did not hold, and said nothing of the file. With
one of two declarations unread, it moved the other alone.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The whole bump is refused, at exit 2

It ends as `headwater check` does on a refused binding, with the file, the
table and the key in its words. It asks no channel and moves nothing. The kind
`headwater/bump` takes that exit to an agent that stops short to the drive's
ops.

- Not taken: the dependency named not moved, at exit 1. The same agent would
  then move it by hand, past a channel that no one could read.

### D2. A declaration that may be the dependency's

A bump rests on an unread declaration in three cases:

1. It is a whole file that can declare the dependency's Package URL type.
2. Its address names the dependency's repository.
3. Its address names no repository, or it gives none, and its entry has the
   dependency's name.

The checkout is read by the same function after a dependency's moves, so a
move that leaves such a file unread is no move.

- Not taken: any unread declaration, as `headwater check` fails for. One
  `FROM $BASE` would stop every bump of its repository for good.
- Not taken: the binding alone. A dependency with a second pin that is unread
  would be left at two versions.

### Consequences

- Good: no pin passes its channel because of a mistake in a settings file.
- Bad: one file that does not parse, such as a test's own, stops the bumps of
  its ecosystem in that repository until it is mended.
