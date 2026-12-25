---
number: 30
title: A cadence is read by weir's one reader and is at least an hour
status: proposed
date: 2026-12-25
supersedes: 5
decision-makers:
- the change headwaters-rules-take-match-and-a-unit-for-each-time's design
- its apply stage, which wrote it into `Config::parse` and `TierReport`
---

# A cadence is read by weir's one reader and is at least an hour

Status: proposed, until the user has seen it as a record. The form of a
length of time is the accepted rule
`a-length-of-time-is-a-whole-number-and-one-unit@90e119624628`, and that one
owner reads it is `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`. The
least cadence and the refusal's path are the change's design's own, so cheap
to change. Nothing here is proposed to Boom. It supersedes record 0005,
[a cadence is a whole number of hours, days or weeks](0005-a-cadence-is-a-whole-number-of-hours-days-or-weeks.md).

## Context and problem statement

A tier's cadence says how often its sources are asked (C.7; vocabulary:
cadence). headwater read it by a function of its own, which took `h`, `d`
and `w`. Every tool now writes a length of time in one form, a whole number
and one of `s`, `m`, `h`, `d` or `w`, and weir's crate `weir-duration` reads
it for each of them, with the words of its refusals.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. weir's reader, with a least time of an hour

`Config::parse` hands each cadence to `parse_duration` with a least time of
`1h`. The reason of record 0005 stands: a source's releases change over
days, so a finer cadence asks a source again for nothing. `90m` is read, and
`30m` and `0d` are refused, naming `1h`. There is no greatest cadence. Each
cadence that record 0005 took is still read, as the same length.

- Not taken: no least time. A cadence of `1s` would scan at every run.
- Not taken: headwater's own reader with two more units. Two readers of one
  form come to differ.
- Not taken: the key's name `interval`. No accepted rule asks for it.

### D2. The refusal names the table and the key

A refusal puts the file, the table and the key before weir's words:
`.config/headwater.toml: [tiers.slow] cadence: ` and then that `1d12h` has
more than one part and to write `36h`. A cadence that is no text reaches
`Config::parse` too, which alone knows the tier: an integer is refused in
weir's words with `, in quotes` after them, and any other type in
headwater's own. A refused file is read as if it held none, as before.

- Not taken: the TOML reader's refusal of a value that is no text. It names
  a type, and not the tier or what to write.

### D3. The JSON gives seconds

A tier's cadence is `cadence_seconds` in a scan's JSON, a number whose field
names its unit, as the accepted rule says of JSON. The text gives the
cadence as the file spells it.

- Not taken: `cadence` beside it. The accepted rule names a text there as
  wrong, and no program of ours reads it.

### Consequences

- Good: one form, and one set of words, in every tool's settings.
- Bad: a program that read `cadence` from the JSON reads `cadence_seconds`
  in its place.
- The cases of `crates/headwater-core/tests/tiers_declaration.rs` hold each
  refusal's words, so a change of weir's words shows there.
