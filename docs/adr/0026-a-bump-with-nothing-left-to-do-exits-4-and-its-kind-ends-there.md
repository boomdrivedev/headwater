---
number: 26
title: A bump with nothing left to do exits 4, and its kind ends there
status: proposed
date: 2026-12-23
decision-makers:
- the change a-bump-with-nothing-left-to-do-ends-by-itself's design
- its apply stage, which wrote it into `headwater_boomdrive::bump` and the
  kind `headwater/bump`
---

# A bump with nothing left to do exits 4, and its kind ends there

Status: proposed, until the user has seen it as a record. That a bump with
nothing left to do ends with nothing submitted and no agent is the accepted
decision
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@1318b128211e`,
which binds D1, D2 and the exit 4 of D3. That the kind has one version is
the accepted rule
`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`,
which binds D4. The rest is the change's design's own, so cheap to change.
Nothing here is proposed to Boom.

It replaces the part of record 0017's D1 that leaves a dependency on a
branch not moved where the branch's head is another commit, and the part of
record 0024's D1 that ends a version that the channel moved back from as a
failure.

## Context and problem statement

A bump can find its work over before it starts: another bump landed the
version, the channel moved back from it, or the branch moved on. The bump
exited 4 for the first and 1 for the others, and the kind sent each to the
agent of `carry`. For a branch, the prompt asked that agent to move the pin
by hand, so a late bump could take a repository back to an older commit.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. One function answers

`Planned::nothing_left` gives, in words for a person, why nothing is left to
do for a dependency, and none where something is. `Plan::nothing_left` is
true where it answers for each dependency. The cases are three:

1. `Verdict::Met`: the checkout pins the version named, or a newer one, and
   D2 names no version.
2. `Verdict::MovedBack`: the channel moved back from the version, wherever
   it is now.
3. `Verdict::MovedOn`: the branch's head is a commit that the launch does
   not name. That head has a capture of its own.

A channel that was not reached, or holds nothing, is none of them. Nor is a
branch whose head the launch names before another commit: that head has no
other bump, so someone looks.

- Not taken: a test of the words of `Verdict::Cannot`. A changed word would
  send a bump to an agent in silence.
- Not taken: `Verdict::Met` for all three. The output would say that the
  checkout pins a version that it does not.

### D2. Moved back from each version that is newer than the pin

Where the channel holds none of the versions named, the verdict is
`MovedBack` only where the channel once held each of them that is newer than
the pin. Where it never held one, the bump names that one and exits 1. No
capture offers such a version, so its launch or its channel's name is wrong.

The same holds where the channel holds an older version named and the pin is
at it or past it: a version named that the pin has not reached, and that the
channel never held, is named, and the bump exits 1. A version that the rules
cannot order against the pin is one that the pin has not reached. So a bump
that moved to the held version, and is made again after a conflict in which
the base took that same version, goes to an agent.

### D3. Such a dependency holds back no other

`End::Out` is the end of a dependency by case 2 or 3. Its line starts with
`not moved`, says why, and ends with `so nothing is left to do for it`. It
gives no exit 1. A daily bump that moved React, and finds that the channel
moved back from forge, exits as it would for React alone. The bump exits 4
exactly where `Plan::nothing_left` is true, and then says so in one line
before the count.

- Not taken: exit 1 beside a dependency that moved. An agent would open to
  do nothing, and the merge of the moved one would wait on it.

### D4. The kind reads exit 4, and has one version

`headwater/bump@2` is the one package of the kind. Its first stage takes
`{ ev = "stage.exit", is = 4 }` to `landing`. There Flume compares the files
of the place with the base's: with no change it submits nothing and tells
the launcher, and with an agent's repair still in the files it submits the
place.

**The kind needs Flume v0.66.1 or later.** v0.65.0 is the first that reads a
script's exit and ends a place with no change. v0.66.1 is the first that
reads such an exit past the stage's bound. A Flume before v0.65.0 refuses
the launch and names the evidence that it does not know.

- Not taken: version 1 of the kind kept beside it, for a host with an older
  Flume. No repository's lock names the kind and no outside account uses it,
  so two prompts and two statecharts would be kept for no one.
- Not taken: a final state of its own for exit 4. An agent's repair in the
  files would then never be submitted.

### Consequences

- Good: a bump with no work reaches no agent and no person.
- Good: no agent takes a pin on a branch back to an older commit.
- Bad: a channel that moved back by mistake, and takes the version again
  later, finds the bump over. The next run captures the version again.
- Bad: a host with a Flume older than v0.65.0 runs no bump by the kind.
