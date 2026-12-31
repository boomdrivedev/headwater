---
number: 34
title: A release names the advisories it fixes
status: proposed
date: 2026-12-30
decision-makers:
- the fix headwater-names-only-the-advisories-a-new-version-fixes, in its code stage
---

# A release names the advisories it fixes

Status: proposed, until the user has seen it as a record. That a release names
only what it fixes is what the fix was asked for. How that is read is this
stage's own choice, and cheap to change.

## Context and problem statement

A release's fact `advisories` starts its bump at once, past the day's window,
and offers a release held back at once. It named every advisory of the pin in
use, on each newer release alike. So a release that leaves the weakness open
passed the window too, and said that it was a security fix.

## Decision outcome

A release fixes an advisory that names a pin it would replace and does not
name the release. Where an advisory names a pin, a run asks the same advisory
lookup about each release that its report holds of that dependency.

- **An alias counts.** An advisory of another database for the same weakness,
  by their aliases, that names the release leaves it open.
- **No answer is not a fix.** Where the lookup does not answer of the release,
  the fact is `unread`, the dependency is unread with the reason, and it is
  still reported affected.
- **Nothing new is stored.** The held state keeps the advisories of the pins.
  The answers of the releases are asked at each run, as those of the pins are.

- Not taken: the fixed versions that an advisory's own ranges give. headwater
  would match ranges for each ecosystem, which OSV does already.
- Not taken: every release of every dependency asked about. A release of a
  dependency that no advisory names has nothing to fix.

### Consequences

- Good: only a release that fixes an advisory passes the day's window.
- Bad: a run with an affected dependency asks OSV a second round, and reads its
  advisories again.
- Bad: a release captured while OSV did not answer of it goes with the day's
  bump, as one does whose pin's advisories are unread. Its capture lands once.
