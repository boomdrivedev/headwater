---
number: 21
title: A capture names each repository in its raw material, its excerpt and its failures
status: proposed
date: 2026-12-15
decision-makers:
- the change headwater-says-which-packages-a-repository-takes's design
- its apply stage, which wrote it into `headwater_boomdrive::run`
---

# A capture names each repository in its raw material, its excerpt and its failures

Status: proposed, until the user has seen it as a record. That a
release's capture names each repository of the drive that takes it is
the invariant `a-releases-capture-names-each-repository-that-takes-it`
(section 9), which keeps each repository's version in the raw material
and the brief. How the raw material, the excerpt and the completion name
each repository is the change's design's own (D5), made on the rules
written, so cheap to change. It is proposed to Boom as the decision
`a-capture-names-each-repository-in-its-raw-material-excerpt-and-failures`.

## Context and problem statement

A capture's raw material held the notes and `release.json`; its excerpt
said "the repository pins" the pin and argued with each declaration's
place; and a failure named the declaration's location or the
dependency's identity. millpond's brief is the item's excerpts (millpond
131), and a host's clones lie under `<owner>/<name>/`. weir refuses a
fact of no values.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D5. A capture names each repository in its raw material, its excerpt and its failures

- `repositories.json`, at the key beside `release.json`: a JSON list of
  each repository that uses the release, in order, each with
  `repository`, `offered`, `pin`, `level`, `advisories` (the fact's
  value), `host_steps`, `moves` and `places`, its declarations'
  locations and claims.
- The excerpt's assertion: `<label> <version> is released; <repository>
  pins <pin>, <repository> pins <pin>.`, for each stated-for repository
  in order. Its `argues_with`: each place of their declarations, written
  `<repository>/<place>`, each once, in order.
- Each failure of a repository's report keeps its `what`, the location
  or the identity, and its `why` begins `<repository>: `.
- A release no repository takes carries no fact `offered_to`.

A place is written under its repository, as a host's clones lie under
`<owner>/<name>/`, so `flake.nix:42` of two repositories never reads as
one.

- Not taken: `<repository>:<place>`. `flake.nix:42` would read
  `acme/web-app:flake.nix:42`, two colons of two meanings.
- Not taken: the repository in a failure's `what`. The pack and a reader
  take `what` as the declaration or the dependency.
- Not taken: `offered_to = "none"`, as `advisories` says `none`. A reader
  of `offered_to` sends a place to each value, and `none` would read as
  a repository's name.

### Consequences

- Good: a fixer reads what each repository pins, and where, from one
  capture, and a failure says whose report it is of.
- Bad: a reader of the excerpt's words sees its assertion and places
  change form. millpond keeps a key once, so a capture already kept
  keeps its words, and no rule reads an excerpt.
