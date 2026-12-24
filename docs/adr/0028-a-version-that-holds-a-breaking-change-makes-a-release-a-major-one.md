---
number: 28
title: A version that holds a breaking change makes a release a major one
status: proposed
date: 2026-12-24
decision-makers:
- the change headwater-takes-a-breaking-version-as-a-major-one's design
- its apply stage, which wrote it into `headwater_core::breaking_changes`
---

# A version that holds a breaking change makes a release a major one

Status: proposed, until the user has seen it as a record. That headwater
offers a version as a major one where any version after the pin, up to that
one, holds a breaking change, and that a version that says nothing is never
read as a no, is the accepted decision
`a-version-that-timber-calls-breaking-is-offered-as-a-major-one@e65fc1c1e75a`.
The rest is the change's design's own, so cheap to change. The boomdrive
planner confirmed two parts of it on 2026-12-24: a prerelease that holds a
breaking change is a major one too, and a version that timber could not read
holds back only a release that it stands before or at. Nothing here is
proposed to Boom.

The statement's clause 70 reads a level from the two versions alone. The
accepted decision is newer and governs. What clause 70 guards stands: no
level is read from notes, a date or an advisory.

## Context and problem statement

While a component's major version is 0, a breaking change bumps its minor
version, as a feature does. The default rules start a bump at once for a
minor on a timber channel, so a breaking change went out as a feature.
timber `v0.30.0` answers of each version whether it holds one.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. One function gives the level

`breaking_changes::level` is major where a version after the pin and up to
the release holds a breaking change, and the version rules' level otherwise.
The report and the store's event both call it. A prerelease is no exception,
since a drive can send its prereleases on without a person.

- Not taken: the lookup lists each version between as a release. A run would
  offer versions that the channel does not hold (record 0013).
- Not taken: a mark on the release alone. The lookup does not know the pin.

### D2. The lines come from the family's section or git-cliff's mark

A line that says what broke is a list item under `Breaking changes`, or one
that holds `[**breaking**]`, which git-cliff's default template writes. They
are read only of a version that timber says holds a breaking change, and one
with no such line is still said.

- Not taken: the whole notes of each such version. The decision asks for the
  line.

### D3. The store keeps the versions as an upstream fact

The event `Scanned` gives them as the upstream fact `breaking`, a JSON list.
The publisher states it, and an older headwater on another host of the drive
reads the event all the same.

- Not taken: a property of its own. The schema admits none, so an older
  headwater could not read the store.
- Not taken: the level alone. A pin that moved past the change would keep it.

### D4. A capture joins the changes of every repository it is stated for

The capture's level is major where any of them has one since its own pin.
The oldest pin can be on no timber channel, where headwater knows of none.

### D5. A version that could not be read holds the release back

Where timber could not read whether a version in the span holds a breaking
change, the package is unread with the reason, the last answer stands, and
the run fails the package, so that its source runs again. `headwater check`
says it beside the pin and passes. The words name each such version, give
each reason once, and say the two ways out: a checkout of the repository on
that computer, through which timber reads its versions, or the pin moved by
hand. A version outside the span changes nothing, since one lost old version
would else hold back every update for good.

- Not taken: the release offered as a major one. A person would be told of a
  breaking change that nobody saw.
- Not taken: an end to the asking. The answer comes by itself once timber can
  read the version.

### Consequences

- Good: a breaking change reaches a person with the words that say what broke.
- Bad: one that no commit names goes out as a feature, as the decision
  accepts.
- Bad: a package that another drive publishes is unread on a computer with no
  checkout of its repository, until a person acts on the words.
