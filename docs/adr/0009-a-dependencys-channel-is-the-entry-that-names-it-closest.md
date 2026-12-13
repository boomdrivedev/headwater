---
number: 9
title: A dependency's channel is the entry that names it closest
status: proposed
date: 2026-12-12
decision-makers:
- the change each-pin-is-held-to-its-dependency-channel's design
- its apply stage, which wrote it into `headwater_core::config`
---

# A dependency's channel is the entry that names it closest

Status: proposed, until the user has seen it as a record. That a
consumer names a dependency channel for each producer in
`.config/headwater.toml`, as a `[[timber]]` entry's `channel` or a
`[[git]]` entry's `branch`, is the accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
how one entry is chosen for an identity, and what the file refuses, is
the change's design's own (D1), made on the rules written, so cheap to
change. It is proposed to Boom as the decision
`a-dependencys-channel-is-the-entry-that-names-it-closest`.

## Context and problem statement

A scan, `headwater check` and `headwater bump` each ask which channel a
producer is held to. A `[[timber]]` entry names identities outright or
by a prefix, and `Config::timber_for` took the entry that named an
identity closest, outright before a prefix, with no rule between two
alike. A `[[git]]` entry now names a branch the same way, so one
identity can be named by entries of both kinds, and by two prefixes of
different lengths. The three readers must never disagree about which
entry holds a producer.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The closest entry of either kind

An identity's dependency channel is the `[[timber]]` or `[[git]]` entry
that names it outright, else the one whose matching prefix of it is
longest; an identity no entry names has none.
`Config::dependency_channel` gives it, and `timber_for` answers only
where it is a `[[timber]]` entry, so the scan, the check and the bump
read one rule. With a `[[timber]]` prefix `pkg:github/boomdrivedev/`
and a `[[git]]` entry naming `pkg:github/boomdrivedev/schemas`
outright, schemas is held to its branch and flume to timber's channel.

- Not taken: the kinds ranked, timber before git or git before timber.
  A narrower entry of the other kind would lose to a broader one.
- Not taken: outright before a prefix, with two prefixes alike, as a
  tier is placed. A family prefix beside one producer's longer prefix
  would leave that producer with no channel.

### D2. Two entries alike are refused

`Config::parse` refuses a file in which two entries, of either kind,
name one identity outright or give one prefix, naming it and saying two
entries name it, so at most one entry is closest. It refuses a
`[[git]]` entry that gives no `branch`, naming what the entry names.

- Not taken: two entries alike give the identity no channel and are
  both named, as two tiers alike place nothing. A gate would refuse a
  pin for a reason only the file holds, which `parse` can say at once.

### D3. The same keys for both kinds

A `[[git]]` entry takes `identities` and `prefixes`, as a `[[timber]]`
entry does, beside `branch`, and no `input`: a dependency's
declarations already locate each pin, in whichever lockfile.

- Not taken: the `identity` and `input` of the narrative
  `every-promotion-passes-one-gate`'s sketch. The two kinds would read
  differently, and an input names one lockfile alone.

### Consequences

- Good: the scan, the check and the bump read one dependency channel for
  each producer.
- Good: a family prefix and a producer's own entry stand together, the
  narrower one winning.
- Bad: a file that named one identity in two `[[timber]]` entries, read
  before with the later winning, is now refused. No repository of the
  family holds such a file.
