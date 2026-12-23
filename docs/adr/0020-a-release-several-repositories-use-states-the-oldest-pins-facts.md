---
number: 20
title: A release several repositories use states the oldest pin's facts
status: proposed
date: 2026-12-15
decision-makers:
- the change headwater-says-which-packages-a-repository-takes's design
- its apply stage, which wrote it into `headwater_core::drive` and `headwater_boomdrive::run`
---

# A release several repositories use states the oldest pin's facts

Status: proposed, until the user has seen it as a record. That a
release's capture names in `offered_to` each repository of the drive
that takes it and uses an older version of it is the invariant
`a-releases-capture-names-each-repository-that-takes-it` (section 9).
Which facts one capture states for several repositories is the change's
design's own (D4), made on the rules written, so cheap to change. It is
proposed to Boom as the decision
`a-release-several-repositories-use-states-the-oldest-pins-facts`.

## Context and problem statement

A drive has one inbox, which keeps one capture per key. Each repository's
report states a release's facts against that repository's pin: its level,
its advisories and the steps by hand since it (71). The statement takes a
dependency's pin as the oldest of its declarations' pins, its level
against that pin, and its advisories as those naming any of its pins (4,
70, 71). weir states a fact's values as text, numbers or truths.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D4. A release several repositories use states the oldest pin's facts

`headwater_core::drive::releases` takes the reports of the run's
repositories, each with its name, in the order read, and gives each
release once, in the order of first appearance:

- **Who uses it.** Each repository whose report holds the release in a
  dependency's `newer`, with whether it is offered: its dependency is
  not `ignored`.
- **`offered_to`.** The names of those offered, each once, in order.
- **Stated for.** The repositories offered, else every one that uses it.
  Their oldest pin is found by the dependency's version rules, the first
  read where two are alike or undecided. Its repository's dependency and
  release give the capture's facts, move, steps by hand and
  `release.json`.
- **`advisories`.** The advisories any of the stated-for repositories'
  facts names, each once, sorted; else `unread` where any of theirs is
  `unread`; else the oldest pin's own word.
- **`lookup`.** Each release lookup that lists the release for any of the
  stated-for repositories, each once, so a rule that matches a timber
  channel's version matches it whichever pin is oldest.
- **The key's label.** The first label a watch-list declaration of the
  identity gives in any report read, whether or not its repository uses
  an older version, so a release's key does not move as repositories
  fall behind.

`headwater_boomdrive::run` builds one capture of each, with `offered_to`
among its facts where any repository is offered. The repositories a
release is offered to are, for the drive, that dependency's
declarations: the oldest pin gives the greatest level and every step by
hand since any of their pins, so no rule reads a smaller step than a
repository would take, and an advisory naming any of their pins reaches
the rule that matches advisories.

- Not taken: one capture for each repository. The inbox keeps one capture
  per key, and the claim breaks with one capture for each repository of
  a release.
- Not taken: the newest pin's facts. A routine rule would bump a
  repository a major behind.
- Not taken: facts for each repository inside `offered_to`, as objects.
  weir states a fact's values as text, numbers or truths, and the
  claim's `offered_to` is a list of names.
- Not taken: the advisories of the oldest pin alone. An advisory naming
  only a newer pin would reach no rule.

### Consequences

- Good: a rule reads one capture's facts as the greatest step any
  repository it is offered to takes, with every advisory naming one of
  their pins.
- Bad: the oldest pin's level holds back a repository a patch behind:
  where another is a major behind, the routine rule does not match, and
  the release goes to a person for both, until a person's
  `[updates] ignore` or a bump of the repository behind moves it.
