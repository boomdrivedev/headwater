---
number: 5
title: A cadence is a whole number of hours, days or weeks
status: superseded
superseded-by: 30
date: 2026-12-08
decision-makers:
- the change a-headwater-run-asks-only-the-tiers-that-are-due's design
- its code stage, which wrote it into `Config::parse`
---

# A cadence is a whole number of hours, days or weeks

Status: superseded by record 0030,
[a cadence is read by weir's one reader and is at least an hour](0030-a-cadence-is-read-by-weirs-one-reader-and-is-at-least-an-hour.md).
headwater keeps no reader of a cadence of its own.

## Context and problem statement

A tier's cadence says how often its sources are asked (C.7; vocabulary:
cadence). Until this change headwater read a cadence as a string, gave
it in the report and read no length from it, since every run scanned
every tier. A run that asks only the tiers that are due compares the
time asked with a tier's last complete scan plus its cadence, so a
cadence needs one spelling with one length, and a file that spells it
otherwise needs a refusal that says why.

## Considered options

1. A whole number greater than nought followed by `h` for hours, `d` for
   days or `w` for weeks: `12h`, `1d`, `2w`.
2. ISO 8601 durations: `PT12H`, `P1D`, `P2W`.
3. Option 1 with minutes too, as `30m`.

## Decision outcome

Option 1. A cadence is `^[1-9][0-9]*[hdw]$`. `Config::parse` reads each
cadence, the default tier's among them, into a `time::Duration`, given by
`Config::cadence_length(tier)` beside `Config::cadence(tier)`, which keeps
the spelling the report gives. Any other spelling refuses the file,
naming the tier and saying its cadence is not a whole number of hours,
days or weeks; the reading then reads the checkout as if no file stood,
the default tier alone, and names the file unread with the refusal.

Option 2 was not taken: `P1D` is unlike the `7d` that C.7, the site and
every tiers declaration already spell, and a person reads `7d` at a
glance. Option 3 was not taken: a source's releases change over days,
so a cadence finer than an hour asks a source again for nothing, and
minutes are cheap to add should a source want them.

### Consequences

- A file whose cadence was spelt otherwise is refused, which is
  breaking for it; no version before this one read a cadence's length,
  and the fix is one word in the file.
- The tiers declaration's refusals are one table of cases,
  `crates/headwater-core/tests/tiers_declaration.rs`, with a case for a
  cadence in words beside each other kind of refusal
  (`wrong-input-is-one-table-of-cases-for-each-input`).
