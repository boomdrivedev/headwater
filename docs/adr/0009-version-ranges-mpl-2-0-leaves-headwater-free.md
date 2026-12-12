---
number: 9
title: version-ranges' MPL-2.0 leaves headwater free
status: proposed
date: 2026-12-12
decision-makers:
- the code stage of the chore headwater-is-licensed-mit-or-apache-2-0
---

# version-ranges' MPL-2.0 leaves headwater free

Status: proposed, until the user has seen it as a record. The choice is
the chore's code stage's own, made on the rule written and cheap to
change: one entry of `deny.toml`.

Deciders: the code stage of the chore
`headwater-is-licensed-mit-or-apache-2-0`, which found the crate.

Sources: `a-tools-dependencies-leave-its-license-free@76620f367e51`,
`each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`; the chore's
`proposal.md`; the Mozilla Public License 2.0, sections 3.2 and 3.3.

## Context and problem statement

headwater is licensed MIT OR Apache-2.0, and its gate fails a dependency
that has no license or a license that would bind headwater's own
(`a-tools-dependencies-leave-its-license-free`). The invariant names a
strong copyleft license, such as GPL-3.0, as one that binds each binary
that links it, and MIT, Apache-2.0, BSD and ISC as ones that do not.

When `root:licenses` first read the workspace, every crate passed boom's
list but one: `version-ranges` 0.1.3, from the pubgrub project, whose
only license is MPL-2.0. `pep440_rs` 0.7 and `pep508_rs` 0.9 take it,
and headwater-core takes those to read Python's versions and
requirement lines as Python's packaging reads them, so headwater's
binary links it. `weir-schema`, which headwater-store's tests take, takes
it too.

MPL-2.0 is a copyleft on each of its own files. A larger work that holds
them may carry its own license (section 3.3), and one who gives the
larger work as a binary tells its recipients where the MPL-2.0 files'
source is (section 3.2). It never binds the license of a file it does
not cover.

## Considered options

1. Allow MPL-2.0 for `version-ranges` alone, by name, in `deny.toml`'s
   exceptions, and keep the list boom's.
2. Add MPL-2.0 to `deny.toml`'s list, for every crate.
3. Take no crate that brings `version-ranges`: read PEP 440 and PEP 508
   with code of headwater's own, or another crate.

## Decision outcome

Option 1. MPL-2.0 leaves headwater free to be MIT OR Apache-2.0, so by
the invariant's own words the gate lets it through. Naming the crate
keeps the family's list as boom's, and a second crate under MPL-2.0
fails the gate until a change names it, so each is seen once.

Option 2 lets every later MPL-2.0 crate in unseen, and parts headwater's
list from the family's. Option 3 rewrites a reader of Python's versions
that the scan relies on, for a license that does not bind headwater.

### Consequences

- `root:licenses` passes with `version-ranges` and fails another crate
  whose only license is MPL-2.0.
- headwater's released binaries hold `version-ranges` under MPL-2.0. Its
  source is on crates.io at the version `Cargo.lock` names. No tool of
  the family ships a notice of each dependency's license beside its
  binaries, and none is added here.
- If the user rules that a file-level copyleft binds a tool's license,
  this record is superseded and option 3 is the change that follows.
