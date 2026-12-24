# Design

## Context

See proposal.md for why. What stands today, from record 0028 (D5):

- `breaking_changes::hold_back` turns timber's listing into an unreached one
  where a version of the span, after the pin and up to the release, could
  not be read. The release, its notes and the versions are dropped there,
  and only the sentence of `not_offered` goes on.
- That sentence is recorded as the lookup's `failed` in the run's `Scanned`
  event, at `asked_at`. A failure with the same words adds no event, and an
  answer after a failure always adds one. So the events already hold the
  first run of each repository that could not read a version, and the run
  that read it again.
- The store's tables keep each lookup's latest failure alone, for one
  repository at a time.
- millpond lands a capture once by its key, and never a second time.
- `Scanned` is closed: a headwater that does not know a property refuses the
  event. A new event is refused by the cloud until the cloud speaks it.

## Goals / Non-Goals

**Goals:**

- One place decides that a release is held back, `hold_back`, as today.
- The day is counted from what the store already holds.
- An older headwater, and the cloud, see no difference in the store.

**Non-Goals:**

- A bump that moves a held-back release.
- A new rule, or a fact that marks the capture.

## Decisions

### D1. The report carries the release held back

`hold_back` keeps returning the listing as unreached, and also returns, for
each identity, the release it held back: this run's `Listed`, the lookup,
and the `UnreadVersion`s of the span. `derive` takes them and builds
`DependencyReport::held_back`, a `HeldBack { release, lookup, unread,
first_unread_at }`, with the function that builds every other release, then
sets the level to `undecided`. The time's name ends in `_at`, as that of
each time that a tool prints as JSON does
(`a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`). The breaking changes known since the pin stay in the
release, so a person reads them too, but they do not set the level: nobody
knows yet whether they are all.

It is none where the report's newer releases already hold the version, from
the last answer, and where an acknowledgement or the prerelease rule leaves
the release out, by the two functions that decide it for newer releases.

- Not taken: put it in `newer`. Every reader of `newer`, the bump among
  them, would then have to know that it is not to be taken.
- Not taken: the level by the number, with a mark. The rules would start a
  bump for a patch.

### D2. The day is counted from the events that are there

A new table, `unread_versions`, holds one row for each repository, identity,
lookup, version and `asked_at` of a `Scanned` event whose lookup failed with
`not_offered`'s sentence. `breaking_changes` gains `versions_not_read`,
which reads the versions back from that sentence, beside the function that
writes it, and one property test holds the pair for any versions. The table
only gains rows, so it is the same in whatever order the events come. Tables
are built again when another build opens the store, so the events already
there are counted.

The store seam gains one method, `unread_versions(identity, lookup)`, which
gives those rows over every repository of the drive, and each repository's
last answer: when it was asked, its pin and its releases. `Memory` and the
drive's store both answer it, held by the seam's suite. A run asks it only
where it holds a release back.

`held::since` is the pure function over them, with the version rules: the
earliest row that names a version of the span and that no later answer
covers, else now. An answer covers a version where its pin is older than the
version and it lists a release at or past it, since `hold_back` would have
refused that answer had the version been unread.

What an older headwater does: it writes and reads the same events as before
this change, and its failed runs are counted. No event is new, so there is
none that a reader can pass over.

- Not taken: a new event, `VersionUnread`. The cloud must define it and
  speak it before headwater may commit one, and an older headwater that
  passes over it would count its day from a later run. It gives nothing that
  the events do not hold.
- Not taken: a property on `Scanned`. An older headwater refuses the event.
- Not taken: count from the latest failure of the table there is. A failure
  whose words change, at a new head or for another reason, would start the
  day again, and a channel that moves daily would never reach a person.
- Not taken: count per release. The release changes at each move of the
  channel, and the version that cannot be read does not.

### D3. The drive decides when it is offered

`drive::held_back(reports)` groups the reports' `held_back` by identity and
version, as `releases` groups the newer ones, over the repositories that
take the package, and states the facts through the same function
(`drive_release`), with the level `undecided`. It gives a release where:

1. the joined `advisories` fact is a list, so an advisory that is not
   withdrawn names the pin of one of them; or
2. the run's time is 24 hours or more past the earliest
   `first_unread_at` of them.

`unread` is a word, not a list, so it passes by the first and waits for the
second, stated as `unread`. A day is 24 hours, which no time zone changes.

OSV knows no `pkg:github` identity, and timber answers for no other, so the
first case needs an advisory lookup that no host binds today. It is held by
tests over given advisories.

- Not taken: decide in each repository's report. One repository's advisory
  would then not speak for the others in the one capture.

### D4. A key of its own

The capture's key is the ordinary key and then `held-back`:
`release/github/boomdrivedev/sluice/0.98.0/held-back`. millpond lands it
once, whichever host offers it, and its raw files lie under it. millpond's
own answers to a wait lie below a capture's key in the same way.

- Not taken: the ordinary key. millpond would then never land the ordinary
  capture of that version. Once timber read it, no bump would start, and the
  person would never be told what the versions say.
- Not taken: the unread version in the key. A person is offered a release,
  and the versions unread change under one release.

### D5. The words are headwater's own

The notes are upstream's words and say nothing of why the release is held
back, so the excerpt is headwater's text, asserted by `headwater`, at the
position `scan`. The notes stay whole in `notes.md`. An example:

```
app 0.98.0 is out, and headwater holds it back: since
2026-12-08T09:00:00Z timber could not say whether 0.98.0 holds a breaking
change. No bump starts for it until timber can.

Why: repository acme/app: no command run in a checkout of it on this host
has named it.

There are two ways out.

1. Let timber read the version. On the computer where headwater runs, make a
   checkout of acme/app and keep it. In one that is there already, run the
   last command alone.

   git clone https://github.com/acme/app && cd app && timber status --page

   The next run then offers 0.98.0 as what its versions say.

2. Read what changed, and move the pin by hand: <the release's link>

   In acme/web-app, which pins 0.97.2:

   sed -i.orig ... flake.nix && rm flake.nix.orig && nix flake lock
```

The move is `moves`, which the ordinary capture carries. Where no ecosystem
spells one, the text says to write the release's version in place of the
pin, and the command finds the pin's lines: `git grep -n -F -e '<pin>' --
'<file>'`. Pin and file go through one function that quotes a word for a
shell; the owner and name of the clone come from the identity.

`timber status --page` is the command that names a checkout to timber's
serving process. Plain `timber status` names none, so the reason that the
lookup gives and the site are corrected with it. timber reads the checkout
whatever drive it was named with, so the command names no drive.

- Not taken: the text as a fact. The brief of a person's item is its
  signals' excerpts.

### D6. The default rules stand

`undecided` with a list of advisories matches `release-advisory`, a person at
high, and with any word matches `release-to-a-person`. Neither bump rule
takes the level. The tests take the facts from a capture that the plugin
made, not from facts written by hand.

### Where each decision stands

D1 to D5 go into the next free record of `docs/adr/`, proposed, which names
record 0028's D5 as the decision it adds to: what D5 holds back stays held
back, and only the word to a person is new.

## Risks / Trade-offs

- [The day rests on reading a sentence] → One module writes and reads it, a
  property test holds the pair, and a test holds the words of the events
  there today. A sentence that does not read starts the day later, and
  loses no offer.
- [A repository that is no longer scanned keeps an old row] → A later answer
  of any repository that covers the version ends it. Where none does, the
  version was never read, and the offer comes at the first new run.
- [A host that has not synced counts from its own first run] → Its offer
  comes later, and the key keeps it to one.
- [A repository that starts to hold the release back after it was offered,
  or an advisory published after, brings no second word] → The rule is once
  for each version and package. The run still fails the package, and the
  next version is offered anew.
- [The first way out needs access to the publisher's repository] → The
  second does not.

## Migration Plan

The tables are built again at the first opening. A version that has been
unread for more than a day is offered at the first run. Going back needs
nothing: the older build builds its own tables from the same events.
