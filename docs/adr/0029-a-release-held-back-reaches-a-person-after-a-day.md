---
number: 29
title: A release that is held back reaches a person, at once or after a day
status: proposed
date: 2026-12-24
decision-makers:
- the change a-held-back-update-reaches-a-person's design
- its apply stage, which wrote it into `headwater_core::breaking_changes`, `held::since` and `drive::held_back`
---

# A release that is held back reaches a person, at once or after a day

Status: proposed, until the user has seen it as a record. That headwater
never reads a version that says nothing as one with no breaking change is
the accepted decision
`a-version-that-timber-calls-breaking-is-offered-as-a-major-one@e65fc1c1e75a`,
which this record carries out. It adds to decision D5 of record 0028: what
that holds back stays held back, and only the word to a person is new. The
rest is the change's design's own, so cheap to change. Nothing here is
proposed to Boom.

## Context and problem statement

Where timber cannot say whether a version after the pin holds a breaking
change, headwater offers no release at or past that version. It said so
only as a failure of its run, which reaches no person, so a security fix
could wait there unseen.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The report carries the release held back

`hold_back` also returns, for each identity, the release it held back, the
lookup and the versions it could not read. The report gives them apart from
the newer releases, as `held_back`, at level `undecided`, with the time as
`first_unread_at`
(`a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`).

- Not taken: the release among the newer ones. Every reader of them, the
  bump among them, would have to know that it is not to be taken.
- Not taken: the level by the number, with a mark. The rules would start a
  bump for a patch.

### D2. The day is counted from the events that are there

The store's table `unread_versions` holds one row for each version that a
`Scanned` event's failure names, read back from its sentence, by repository
and time. The day starts at the earliest run of the drive that could not
read a version of the span, and that no later answer covers. An answer
covers a version that is after its pin and at or before a release it lists.

- Not taken: a new event, or a property of `Scanned`. The cloud or an older
  headwater would refuse it, and it gives nothing that the events do not
  hold.
- Not taken: the latest failure's time. A channel that moves daily would
  start the day again at each move.
- Not taken: a day for each release. The release changes at each move of
  the channel, and the version that cannot be read does not.

### D3. The drive decides when it is offered

A release held back is offered at once where an advisory that is not
withdrawn names the pin of a repository that takes it, and otherwise 24
hours after the day started for any of them. Advisories that could not be
read are no advisory, and wait.

- Not taken: each repository's report decides. One repository's advisory
  would not speak for the others in the one capture.

### D4. A key of its own

The capture's key is the ordinary key and then `held-back`, so millpond
lands it once, and still lands the ordinary capture once timber can read the
version.

- Not taken: the ordinary key. No bump would start once the version is read.
- Not taken: the unread version in the key. A person is offered a release.

### D5. The words are headwater's own

The excerpt says why the release is held back, since when, and two ways out,
each with a command to paste: a checkout that lets timber read the version,
named to it by `timber status --page`, or the pin moved by hand. Where no
ecosystem spells the move, or where it would put text that a shell acts on
into a command unquoted, the command finds the pin instead.

- Not taken: the text as a fact. A person's item is briefed by excerpts.

### Consequences

- Good: a security fix that is held back reaches a person, and a read that
  failed once says nothing.
- Good: the default rules stand, since each takes `undecided` to a person.
- Bad: the day rests on reading a sentence. One that does not read starts
  the day later, and loses no offer.
- Bad: no advisory lookup bound today knows a package on a timber channel,
  so each such release waits its day.
- Bad: a repository that starts to hold the release back after it was
  offered, or an advisory published after, brings no second word.
