# Design

## Context

See proposal.md, Why. The rule is the accepted invariant
`a-gate-check-fails-what-it-cannot-read@8591711fbf84`: a check that a
gate requires fails each thing in its scope that it cannot read. Its
"does not break it" leaves out an input outside the check's scope, such
as a third party's package that no binding names. The brief sets the
pin check's scope: a declaration is in it where its description can
declare a dependency that the binding names. The decisions below are
this change's own, made on that rule and the written rules, and cheap
to change.

What headwater reads today:

- Each dependency description reads the files the checkout tracks and
  gives `Deps`: dependencies, and `Unread` entries, each naming its
  description's profile, its location and why
  (`crates/headwater-core/src/declaration.rs`). A file that does not
  parse is one unread entry at its path; a declaration within a file
  that headwater cannot read is one at its own location, as
  `flake.lock#/nodes/tools` for an input of type `git`, or
  `Cargo.toml#/dependencies/serde` where `Cargo.lock` does not parse.
- `reading::DESCRIPTIONS` lists the ten descriptions by profile.
- `headwater check` refuses a binding that it cannot read before it
  reads the checkout, and exits 2
  (`crates/headwater/src/check.rs`), so the one unread entry no
  description gives, the tiers declaration's, never reaches the
  judgement.
- `check::judge` copies `reading.deps.unread` into `Check.unread`, and
  `Check::passed` reads the refused and unreached pins alone
  (`crates/headwater-core/src/check.rs`).

## Goals / Non-Goals

**Goals:** the check fails each unread declaration that may hold a pin
of a dependency the binding names, and passes over no other; the text,
the JSON and the exit say which.

**Non-Goals:** a second reading of what a description could not read,
to narrow its scope (D1); any change to what a description reads or to
the reasons it gives.

## Decisions

### D1. A description's scope is the Package URL types it can declare

Each description states the Package URL types of the identities it can
declare. An unread declaration of that description is in the check's
scope where the binding names a dependency of one of those types:

| profile | types |
|---|---|
| `nix-flake`, `devenv` | `github` |
| `github-actions` | `github`, `docker` (a `docker://` step) |
| `cargo` | `cargo`, `github` (a git dependency on GitHub) |
| `npm` | `npm`, `github` (a `github:` or git dependency) |
| `python` | `pypi`, `github` (a git requirement on GitHub) |
| `go` | `golang` |
| `mise` | `github`, `cargo`, `npm`, `pypi`, `golang` |
| `container-images` | `docker` |
| `watch-list` | every type |

The types are a third column of `reading::DESCRIPTIONS`, a
`Types` value of each description module, `Of(&[..])` or `Every`, so a
description cannot be added without them. A lookup by profile,
`reading::types_of`, gives a description's types, and none for a name
that is no description's.

- Not taken: narrow an unread declaration by what it says, as a flake
  input of type `path` or a `Dockerfile` argument. The description could
  not read it, so what it holds is not known; reading it twice makes a
  second reader of every description.
- Not taken: fail every unread declaration. A `Dockerfile` that names a
  build argument can hold no GitHub repository's pin, and the invariant
  leaves an input outside the check's scope alone.
- Not taken: the identities each description can declare, not their
  types. An unread declaration gives no identity, and an entry's prefix
  is spelt by type first.

### D2. The binding names a type by an entry's identity or prefix

`Config` answers whether a `[[timber]]` or `[[git]]` entry names a
dependency of a type: an entry's identity whose Package URL type is it,
or a prefix `p` where `pkg:<type>/` begins with `p` or `p` begins with
`pkg:<type>/`. So `pkg:github/boomdrivedev/` names `github` alone, and
`pkg:` names every type. For `Every`, any entry names a dependency of
the description. The test is by spelling, as an entry's closeness to an
identity is (`Entry::closeness`). `[tiers]` and `[updates] ignore` name
no dependency channel, and no part of the scope.

- Not taken: the types of the dependencies the checkout's reading holds
  with a dependency channel. A bound producer whose only declaration is
  the unread one has no such dependency.

### D3. An unread entry of no description fails

An unread entry whose description is none of `reading::DESCRIPTIONS`
fails the check, since the check cannot show it outside its scope. No
such entry reaches the judgement today (Context).

### D4. The check marks each unread declaration with whether it fails

`Check.unread` holds each unread declaration in the reading's order,
its description, location and reason as now, beside `fails`: whether it
is in the check's scope. `Counts` gains `unread`, the number that fail,
and `Check::passed` requires none. `check::asks` is unchanged: an unread
declaration asks no channel.

```json
"unread": [
  {"description": "cargo", "location": "Cargo.toml#/dependencies/serde",
   "reason": "the lock Cargo.lock does not parse: …", "fails": true},
  {"description": "go", "location": "go.mod",
   "reason": "go.mod does not parse: …", "fails": false}
],
"counts": {"held": 1, "refused": 0, "unreached": 0, "unread": 1, "no_channel": 41}
```

- Not taken: two lists, one of the unread declarations that fail and
  one of the rest. A program that reads `unread` now keeps reading it,
  and the reading's order stays whole.

### D5. The text gives an unread declaration's verdict as a pin's

Each unread declaration has a line after the pins' lines, in the
reading's order, with its verdict where a pin's line has its own:

```text
schemas commit 3713d3138a934704e357f70c646e2c693f96c8ba at flake.lock#/nodes/schemas, branch stable: held
Cargo.toml#/dependencies/serde (cargo): unread: the lock Cargo.lock does not parse: …
go.mod (go): unread, and can declare no dependency the binding names: go.mod does not parse: …
1 held, 0 refused, 0 unreached, 1 unread; 41 dependencies with no dependency channel
```

- Not taken: the line `not read: <location> (<description>): <why>`,
  which says nothing of whether it fails.

### D6. Record 0012 is amended, and Boom takes no new claim

`docs/adr/0012-the-check-fails-a-pin-it-cannot-show-held-and-asks-nothing-of-an-unbound-one.md`
is the record that covers the check's unread declarations: its D2 says
that one fails nothing, and its options not taken name failing one. Its
D2 is amended to the scope of D1 and D2 here, with this design's options
not taken and the invariant as its source, and its head says that the
Boom decision it was proposed as was withdrawn into
`a-gate-check-fails-what-it-cannot-read`. The scope by type is
headwater's own choice, so it is this change's design and the record,
and no claim of Boom: the person, 2026-12-16, "They all need to be
either invariants or ADRs that are broadly applicable. Otherwise that
should have been in the OpenSpec, I think."

## Risks / Trade-offs

- [A consumer's gate goes red on a declaration it never saw unread, as
  a mise tool written by its registry's short name, or a flake input of
  type `indirect` or `path`, where the binding names GitHub
  repositories] → the line names the location and why, and the reason
  of each says how headwater reads it: the backend written in
  `mise.toml`, an input on GitHub. The gate then holds what it could not
  see before, which the invariant asks.
- [A description's types drift from the identities it declares] → the
  types are a column of `DESCRIPTIONS`, and a test reads a checkout with
  a declaration of each type of each description and holds each
  identity to its description's types.
- [A prefix spelt other than an identity is] → it names the type its
  spelling begins, as it names identities in `closeness`, so the scope
  and the channel agree.

## Migration Plan

None in headwater. A consumer whose gate requires `headwater:check`
reads the new lines once it takes this version, and makes each
declaration in its scope readable.
