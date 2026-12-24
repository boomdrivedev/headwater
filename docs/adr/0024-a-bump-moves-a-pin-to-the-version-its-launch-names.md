---
number: 24
title: A bump moves a pin to the version its launch names
status: proposed
date: 2026-12-23
decision-makers:
- the change a-bump-takes-only-the-version-that-was-judged's design
- its apply stage, which wrote it into `headwater_boomdrive::bump`
---

# A bump moves a pin to the version its launch names

Status: proposed, until the user has seen it as a record. That a bump
holds the version it was launched for is the accepted decision
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`,
that a dependency moves only to a version its dependency channel offers is
the accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`,
and which notes the steps by hand come from is the accepted invariant
`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`.
They bind D1, D2 and D4. D3 and D5 are the change's design's own (its D3
and D9), so cheap to change. Nothing here is proposed to Boom.

It replaces, for a timber channel, the part of record 0013's D1 that sends
a dependency to the head whichever release the parameters name, and the
part of record 0023 that attests the head's tag. Record 0026 replaces one
part of D1: a version that the channel moved back from is no failure of the
bump.

## Context and problem statement

A capture's version is judged: a rule sends a patch or a minor to a bump,
and a major to a person. `bump::plan` moved a dependency on a timber
channel to the channel's head as the bump ran. Where a minor started a
bump and the channel had moved on to a major, the bump took the major,
which no rule judged. It did so for a bump of one release and for the
daily one alike.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The channel can only take a version away

`bump::plan` settles a dependency on a timber channel in this order:

1. The pin is the newest version named, or newer: met. `bump::asks` asks
   nothing about it.
2. The channel is not reached: not moved, with why.
3. The newest of the versions named that the channel holds is the target.
   The pin is the target or newer: met. Otherwise it moves there, at the
   tag that the dependency's tag scheme spells for the target.
4. The channel holds none of them: `Verdict::MovedBack` where it moved
   back from the newest named, and otherwise not moved, since it never
   held it. Both give the head.

With forge pinned at 1.4.0, 1.5.0 named and `stable` at 2.0.0, forge goes
to 1.5.0. The version is spelled as the parameters spell it, whose form is
checked before anything runs, so no text of timber's reaches a shell.

- Not taken: the newest version of no higher level than the one named. It
  lets in a version that a rule holds back for a soak or a person.
- Not taken: no question to timber. A version that the channel moved back
  from would land.

### D2. A channel holds a version by its moves

A channel holds a version where a move goes to it, and no move after the
last such goes to a version that the version rules put before it, or
cannot order against it. So after 0.98.0, 0.97.5 and 0.98.1, `stable` does
not hold 0.98.0: it took a fix and never took 0.98.0 again.
`ChannelHeld::moves` carries the moves to the bump alone, and the check's
JSON does not give them.

- Not taken: every version older than the head. After a move back and a
  later fix, that lets in the version that was moved back from.

### D3. No move passes the version

`bump::carry` commits a dependency's moves only where its pin is then the
version itself, on a channel or on none. `go get` can take a newer version
than the one named, since another module asks for it, and no rule judged
that one. The files are restored, and the words say `its pin 2.0.0 past
1.3.0`.

- Not taken: a newer pin taken as one that reached its version. It is the
  same landing of a version that nothing judged.

### D4. Steps from every version between

The steps by hand come from the notes of each version that was published
after the pin and up to the target, whether or not a channel held it. A
version that every channel passed over still changed what a host needs.
Where one of those notes is unread, or timber refused a channel of the
component, the steps are unread.

- Not taken: only the versions that a channel held. A step in a version
  between them would be missing in silence.

### D5. The commit is read back

The bump keeps the tree that its moves made, and compares it with the tree
of the commit, and reads the tracked files after it. Where a git hook of
the repository changed either, one line, `not as moved`, names the
dependency and the files. The dependency stays moved, the exit is the
same, and the bump mends nothing.

- Not taken: `--no-verify`. The hook is the repository's, and it can hold
  a rule that the merge gate also holds.

### Consequences

- Good: what lands with no one looking is a version that a rule or a
  person judged.
- Good: the same parameters give the same version while the channel holds
  it.
- Bad: where the channel moved twice, two bumps run, one for each version.
- Bad: a version published after the pin with no notes that timber holds
  makes the bump wait for an agent, which reads what that version changed.
