---
number: 6
title: The held state is one JSON file in the clone's git directory
status: proposed
date: 2026-12-08
decision-makers:
- the change a-headwater-run-asks-only-the-tiers-that-are-due's design
- its code stage, which wrote it into `headwater_core::held` and `headwater_core::store`
---

# The held state is one JSON file in the clone's git directory

Status: proposed, until the user has seen it as a record. Where the held
state stands is the statement's (C.6, B.6); its form, the lock and the
merge are the change's design's own, made on the rules written and
behind the store's seam, so cheap to change.

## Context and problem statement

A run that asks only the tiers that are due (15) needs to know, between
runs, each release lookup's last answer for each identity with its time,
and each identity's newest scan and last complete scan. The statement
keeps them under `<git common dir>/headwater/`, written beside the old
and renamed over it under a lock, by identity, release and lookup and
never by repository state (C.6, B.6, 63). A write is all or nothing and
succeeds only at the version read (48, 49), and two runs at once leave
it as if one ran after the other (30).

The Boom rule `every-tools-records-for-a-drive-are-its-livestore-store`
binds the whole system: each record a tool keeps for a drive is an event
of its LiveStore store, and a design that keeps a tool's records
elsewhere names the rule and says why. The held state is not kept in a
LiveStore store, for these reasons. It is kept for one clone of one
repository, never for a drive: a host with no drive runs headwater on
its own (C.8). Everything in it can be discarded (29), so it is a record
of nobody's: it is what the lookups last answered, kept so a run need
not ask again within a cadence. headwater's records for a drive are its
captures, which reach millpond's store through millpond. The
acknowledgements, the one part of the held state that cannot be
discarded, are not part of this decision; where they are kept is decided
with them.

## Considered options

For the form:

1. One JSON file, `held.json`, holding the whole held state.
2. A file per identity.
3. SQLite.

For two runs at once:

1. Each run reads, records what it learned into what it read, and
   writes at the version read; on a moved version it reads and records
   again, to eight tries.
2. A run holds the lock for the whole run.

## Decision outcome

The form is option 1:

```json
{
  "format": 1,
  "version": 12,
  "identities": {
    "pkg:npm/lodash": {
      "scans": {
        "newest": { "began": "2026-12-08T09:00:00Z", "complete": false },
        "last_complete": "2026-12-07T09:00:00Z"
      },
      "lookups": {
        "npm": {
          "answer": { "asked_at": "2026-12-07T09:00:00Z", "notes_lookup": null, "releases": [] },
          "failed": { "asked_at": "2026-12-08T09:00:00Z", "reason": "HTTP 502" }
        }
      }
    }
  }
}
```

`format` is the form's own number: a headwater that meets one it does not
read reads the held state as unread and writes nothing over it. `version`
counts the writes. An identity's `answer` is the lookup's last listing,
notes whole, with the time it was asked; `failed` is kept only while it
is later than `answer`, so a failure never erases the last answer (64).
Every time is RFC 3339, compared as a time and never as text.

The store is a seam, `headwater_core::store::Store`, with one profile,
`GitDirectory`, and a fake, `Memory`, held to one seam suite
(`a-fake-is-proved-by-its-seams-suite-alone`). `GitDirectory::of` asks
git for the checkout's common directory, so every worktree of a clone
reaches one held state. Its write makes `headwater/`, holds
`std::fs::File::lock` on `headwater/lock` while it reads the version on
disk, refuses with `Moved` where it differs from the version read,
writes `held.json.<pid>.tmp`, syncs it and renames it over `held.json`.
A read takes no lock, since a rename is seen whole or not at all. The
lock is released when its file is closed, so a run that dies leaves no
stale lock, which a lock file made with `create_new` would. A checkout in
no git repository has no held state, and the run writes none.

Two runs at once is option 1. `Held::record` keeps, for each identity and
lookup, the later of each field: a listing as the answer where it is
later than the one held, a failure where it is later than both, the
newest scan where it began later, and the last complete scan where it is
complete and began later; of two at one time, it chooses by their
content, never by which came first. So two runs recorded in either order
give one held state, which makes the read, record and write loop serial
in effect (30). Option 2 was not taken: it would make a second run wait
on the first's lookups.

A file per identity was not taken: it writes less, but a write of many
files is not all or nothing without a manifest of its own (49). SQLite
was not taken: it is all or nothing by itself, at the price of a native
library in a static binary for a file read and written once a run.

### Consequences

- A repository with many dependencies writes a file of some megabytes a
  run, since every listing is kept with its notes whole. Splitting it by
  identity under a manifest is a change of the store's profile alone,
  behind the seam.
- Deleting `<git common dir>/headwater/` makes every tier due, and the
  next run rebuilds it (29).
- The held state never drops a lookup's answer, so it can hold an answer
  of a lookup that would no longer be asked about an identity, since the
  binding or the package managers on the asker's path changed. A
  dependency asked in a run is reported from the lookups asked of it in
  that run alone, and one of a tier not asked from every bound lookup's
  answer held. The other way, reporting every answer held for each
  dependency, would give deps.dev's old answer beside npm's new one.
- One held state shared by clones on several hosts waits on the
  statement's answer to it; until then each clone keeps its own.
