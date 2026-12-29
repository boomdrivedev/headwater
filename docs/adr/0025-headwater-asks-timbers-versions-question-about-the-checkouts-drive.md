---
number: 25
title: headwater asks timber's versions question about the checkout's drive
status: proposed
date: 2026-12-23
decision-makers:
- the change a-bump-takes-only-the-version-that-was-judged's design
- its apply stage, which wrote it into `headwater_lookups::timber` and `headwater_store::open`
- the change headwaters-rules-take-match-and-a-unit-for-each-time's design, for D5
---

# headwater asks timber's versions question about the checkout's drive

Status: proposed, until the user has seen it as a record. That a drive is
taken through weir's one reading is the accepted invariant
`every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml`. The
rest is the change's design's own (its D5 to D8), made on the rules
written, so cheap to change. Nothing here is proposed to Boom.

It replaces the part of record 0010
(`0010-the-check-holds-a-timber-pin-to-its-channels-chain-by-version.md`)
that reads the versions a channel held from the chain in timber's
`status.json`. That a pin is held to those versions, by the dependency's
version rules, stands.

## The least timber

**`v0.28.0`**, with protocol 8, is the first version of timber that this
headwater can ask.

- The question `versions` came into timber at the commit `43a02c014`. `git
  tag --contains 43a02c014` in timber's repository, read on 2026-12-23,
  prints `v0.28.0` and no other tag.
- The form that headwater follows is the one at timber's newest commit
  then, `b40e25dcdeef49debf0d5d896c17a381f6838798`, which is `v0.28.0` and
  the head of timber's main. `versions.rs`, `drive/protocol.rs` and the
  spec `versions-question` are there as `43a02c014` wrote them.

Beside an older timber, headwater reads no package on a timber channel:
each is unread, `headwater check` fails on it, and the words say to update
timber. So a set of tools takes the two together.

## Context and problem statement

The timber lookup read `/<owner>/<name>/status.json` at `127.0.0.1:7420`.
timber chose the drive there, the one that a checkout of the repository
last named, and headwater named none. The page gives a channel's head and
chain, and cannot tell notes that are absent from notes that are empty. It
gives no version that every channel passed over. timber's question
`versions` names the drive and gives each version, its notes in one answer
form, and the moves that brought each channel to it.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The question over the socket

`HostTimber` connects to `drive-store.sock` in timber's state folder, under
`XDG_STATE_HOME`, else `HOME`. It reads the first line, and writes the
question only where that line is timber's and gives protocol 8 or later,
since an older timber reads the line as an ask that does not parse. It
waits 60 seconds for the answer, in which timber renders the notes.

- Not taken: the status page where the question is not answered. Two forms
  of one answer would stay, and the page cannot tell absent notes.
- Not taken: `timber status --json`. It needs a checkout of the producer.

### D2. The drive that timber is asked about

It is the one that the command names, by `--drive`, a capture's
configuration or `HEADWATER_DRIVE`, else the drive that keeps the
checkout's repository, else the host's default drive, as weir's
`HostDrives::take_drive` reads the host's files; and `local` on a host with
no `host.toml`, which timber's own commands take there. Where weir takes
none for another reason, as where two drives keep the repository, each
package on a timber channel is unreached with weir's words, and every
other package is reported as it would be.

The drive of headwater's store is as it was: a scan that names none keeps
its state in `headwater_local`.

- Not taken: the store's drive for both. A scan with no `--drive` would ask
  about `local`, where a drive's versions are not.
- Not taken: the store's drive moved too. It moves every host's held state,
  and is a change of its own.

### D3. A channel with no place in the answer is unread

timber leaves out a channel that nothing has moved, and one that the
policy does not declare, alike. headwater takes both as unreached, and
gives both reasons: check the name, or wait for the channel's first
version.

- Not taken: both as a channel with no version. A name spelled wrong would
  read as nothing newer, and hide every version for good.

### D4. Notes that are absent are unread

An `ok` with an empty text is notes that were read and name no step.
`absent`, `refused`, `unreadable` and any other form are unread, with
timber's words.

- Not taken: a fourth value for absent notes. No reader treats it
  otherwise.

### D5. An error of timber is read in two forms

The accepted rule
`every-tool-prints-an-error-in-one-json-form@964c1dff6018` gives an error
one form, an object `error` with `kind`, `message` and `next`. A timber of a
protocol before 10 names its error in `answer`. One function, `ok`, reads both, for
the whole answer, a channel's head, a version's notes and a version's
`breaking`, and tells them apart by the member that is there. The reason
holds the kind, the message as it came and each command of `next`. A kind
that headwater does not know is an error like any other, and an `error`
with no kind or message is of no form that it reads. So is an `error` that is
no object, whatever stands beside it: an `ok` beside it is not read.

Both are read because headwater and timber are two programs on one
computer, and headwater comes first. Without the new form headwater would
not go wrong: it would give the whole JSON as the reason. The older form
goes by a change of its own, once no computer runs a timber of a protocol
before 10, and the least protocol that headwater takes is then 10.

- Not taken: the form chosen by the protocol's number. The member that is
  there says it already.
- Not taken: timber's own members `why`, `what` and `said` read from the new
  form. `message` holds them all.

### D6. The moment of a move is read in two forms

From its protocol 10 on, timber gives `moved_at` as text in UTC, by the
accepted rule `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`,
and before it as a number of seconds. One function, `moment`, reads both, for
a channel's head and for each move, and the two compare as one moment. A text
that is no moment in UTC is read as one that is missing. The number goes with
the older form of an error.

- Not taken: a text in another offset. The rule gives one form.

### Consequences

- Good: one answer serves the scan, the capture, the check and the bump,
  about the drive that the checkout is in.
- Bad: a package whose producer publishes in another drive of the host is
  unread until timber answers for a followed repository.
