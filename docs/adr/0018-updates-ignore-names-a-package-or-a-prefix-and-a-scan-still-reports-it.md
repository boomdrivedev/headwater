---
number: 18
title: Updates ignore names a package or a prefix, and a scan still reports it
status: proposed
date: 2026-12-15
decision-makers:
- the change headwater-says-which-packages-a-repository-takes's design
- its apply stage, which wrote it into `headwater_core::config` and `headwater_core::report`
---

# Updates ignore names a package or a prefix, and a scan still reports it

Status: proposed, until the user has seen it as a record. That a
repository's `.config/headwater.toml` says which packages it takes, by
an `[updates] ignore`, is the accepted decision
`a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when`
(C.7). How an entry names an identity, and what a scan does with a
dependency an entry names, is the change's design's own (D1, D2), made on
the rules written, so cheap to change. It is proposed to Boom as the
decision
`updates-ignore-names-a-package-or-a-prefix-and-a-scan-still-reports-it`.

## Context and problem statement

`Config` reads `.config/headwater.toml` with `deny_unknown_fields`, so a
key it does not define refuses the file. Its tiers and its `[[timber]]`
and `[[git]]` entries name identities outright, in `identities`, or by a
prefix, in `prefixes`. The statement gives the one key `ignore`, naming
an identity "outright or by a prefix" (C.7), and the accepted decision's
example is `ignore = ["pkg:npm/left-pad"]`. headwater reports every
release newer than a pin, and the pin alone decides what is new (9).

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. One list of identities and prefixes ending in `/`

`[updates]` is a table with one key, `ignore`, a list of strings. An
entry ending in `/` is a prefix: it begins `pkg:`, then a type of
letters, digits, `.`, `+` and `-`, then `/`. Every other entry is a
Package URL without a version, as `Identity::parse` reads one. Any other
entry, or any other key of `[updates]`, refuses the file, naming it.
`Config::ignores` is true of an identity an entry spells as
`Identity::parse` spells it, or one a prefix entry begins.

- Not taken: a trailing `*`, as Dependabot's `dependency-name` spells a
  wildcard. No other key of the file spells a pattern, and `*` would read
  as a glob anywhere in the entry.
- Not taken: two keys, `identities` and `prefixes`, as a tier has. The
  statement and the decision name `ignore` alone.
- Not taken: every entry a prefix. `pkg:npm/left-pad` would then ignore
  `pkg:npm/left-pad-plus`.

### D2. A scan reports an ignored dependency whole and marks it

Each dependency of a report says `ignored`, true or false. A dependency
`ignore` names keeps its tier, its lookups, its advisories and every
newer release. The text adds `takes no update ([updates] ignore)` to its
line. `ignore` says what work the repository takes, which is a
recorder's and a fixer's business (36), so it changes only where a
capture is offered.

- Not taken: leave an ignored dependency out of the report. The person
  who reads a scan still learns of a release and of an advisory naming
  their pin.
- Not taken: ask no lookup about it. A tier's scan would then hold no
  answer for it, and the reader would lose the same release and
  advisory.

### Consequences

- Good: a repository says in one line that it takes no update of a
  package, or of each package of one namespace, and a misspelled entry
  refuses the file rather than ignoring nothing.
- Good: a scan's report only gains a field, and a person still sees each
  release and advisory of a package their repository ignores.
- Bad: a prefix matches an identity as headwater spells it, so an npm
  scope's prefix is `pkg:npm/%40types/`, with its `@` percent-encoded as
  Package URL spells a namespace, and `pkg:npm/@types/` names nothing.
