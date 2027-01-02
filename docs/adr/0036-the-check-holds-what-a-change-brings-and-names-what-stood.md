---
number: 36
title: The check holds what a change brings, and names what stood
status: proposed
date: 2026-12-30
decision-makers:
- design, in its rulings of 30 December 2026 (D8 to D10)
- the change a-pin-that-main-holds-already-is-named-and-a-new-one-refused's design (D1 to D4 and D7)
- its apply stage, which wrote it into `headwater_core::reading`, `headwater_core::check` and `headwater check`
---

# The check holds what a change brings, and names what stood

Status: proposed, until the user has seen it as a record. That the check
"refuses a pin that the change brings, and only reports one that the branch
holds already" is the rule
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`,
point 3. How the check tells the two apart is its design's own, so cheap to
change. Nothing here is proposed to Boom.

## Context and problem statement

`headwater check` judges every pin of a checkout alike. So a repository whose
main holds one refused pin cannot require the check: each change would be red
for a pin that it did not bring. `headwater check --base <revision>` names what
the change is merged into. The check must then let a standing pin pass, and
let nothing pass that the base's own files do not show there, a change of
`.config/headwater.toml` included.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The base is read from git's objects alone

The check resolves the revision to its commit, lists that commit's files, and
reads a file's object only when a dependency description asks for it. It checks
out nothing, fetches nothing, and writes nothing. Where git finds no such
commit, or lacks a file that the check reads, the check names the revision and
why, asks no channel, and exits 2. A missing object is never read as a missing
file.

- Not taken: a temporary worktree or `git archive`, which write.
- Not taken: git as a library, a new dependency for three commands.

### D2. Both sides are read under one binding

The base's settings are the fallback of the checkout's. They are asked for a
dependency's channel and component only where no entry of the checkout's own
names it, and the dependency descriptions bound are those of either. So a
producer that the change takes out is held to the base's channel, its archives
are still pins, and a description taken out still reads. An archive that stood
is no new pin where the change first names its component.

A base with no settings file gives no fallback, so a repository's first
settings file makes no standing pin new. Settings of the base that are refused,
or that stand behind a link in the place of `.config`, give none either, and
every pin is then new.

- Not taken: exit 2 on refused settings of the base. It would stop the change
  that mends them.

### D3. A pin of the base stands for one pin, at the same version

A pin is matched with the base's pin of the same dependency at the same
location and version, else with one left over at the same version anywhere. One
that still has a pin of the base at its location moved from it, and the rest
are new. The same version is what the channel is asked about: the version, by
the dependency's version rules, for a timber channel, and the recorded commit
for a branch. Where either side gives none, the two declarations must say the
same and record the same commit.

- Not taken: the location alone. A workflow's and a `go.mod`'s are line
  numbers, so a line added above a pin would make it new.
- Not taken: the version alone. A second pin at a refused version would pass.

### D4. The settings win over the match

Where the change moves a dependency to another channel, or takes it out of the
settings, a pin of it that the base holds is new. The check names the base's
channel and the checkout's. Such a change alone fails nothing. A dependency
that the base's settings name nowhere is no such case.

### D7. A declaration unread on both sides still fails

The check cannot show that it stands as it did, and
`a-gate-check-fails-what-it-cannot-read` fails what cannot be judged.

- Not taken: comparing its text on both sides, which would be a rule of its
  own.

### D8. A producer leaves the settings with its pins

Design's ruling of 30 December 2026. A pin that fails under a producer that the
change takes out stays red, also where its channel cannot be asked, and says to
move or take out the pin first, then the entry. One change that takes out the
entry and every pin of the producer passes and asks nobody, since nothing is
left to judge.

- Not taken: letting a pin pass because its channel cannot be asked.

### D9. A producer that has released nothing on its channel is red

Design's ruling of 30 December 2026. The check refuses the pin, saying that the
repository has not yet released anything on the channel. timber leaves out a
channel that nothing has moved, whether or not it is declared, so the producer's
policy tells it from a misspelt one. headwater reads that policy from the
producer's default branch by `gh api`, only where timber's answer has no place
for the channel. A policy that does not declare the channel, or that cannot be
read, leaves the pin unreached, which is red too.

- Not taken: `not yet` for each channel with no place. A misspelt name would
  read as one to wait for.
- Not taken: a repository that timber's drive holds nothing of. It stays
  unreached with timber's words, since another drive may hold its releases.

### D10. The default branch takes no bolt's channel, and the gate names the branch

Design's ruling of 30 December 2026. A settings file that names `alpha/<name>`
is refused on the repository's default branch, and is named and passes on any
other. A revision does not say which branch it stands for, so the gate gives
the branch that the change lands on, by `--onto`. The default branch is the one
that the clone's HEAD names, as Sluice reads it. A HEAD that names no branch,
or a branch that the clone does not hold, is an error, at exit 2. Without the
flag the check says that it did not judge such a channel, and nothing else of
its answer changes. If Sluice one day hands a check both names, the flag goes
away.

- Not taken: a settings key for the default branch, which could differ from the
  repository's.
- Not taken: the branch's name read from `--base`, which may be a commit.

### Left to design

One question that no code here settles: whether a producer may leave the
settings in a second step.

### Consequences

- Good: a repository can require the check from the day it writes its settings.
- Good: no change of the settings lets a pin through unnamed.
- Bad: the check compares with the revision that it is given. A gate that names
  another than the head it merges into gets an answer about that one.
- Bad: a pin moved to a refused version in one place, while the same version
  left another, reads as held by the base. It cannot be told from a renamed
  file, and the count of such pins did not grow.
- Bad: headwater reads the part of timber's policy that makes a channel, so a
  new way to make one there reads as undeclared here, which is red, until
  headwater knows it.
- Bad: a tracked symbolic link, and a file that a git filter changes, reads
  differently from the base, so its pin counts as new.
