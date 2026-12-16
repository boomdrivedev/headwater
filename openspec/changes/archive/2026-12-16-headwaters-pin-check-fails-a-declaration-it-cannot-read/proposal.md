# Proposal

## Why

`headwater check` names a declaration that it cannot read and fails
nothing, so a gate that requires it passes the pins of that declaration
unseen. A `Cargo.lock` that does not parse can hold a crate or a GitHub
repository that the binding holds to a dependency channel, and the check
goes green on it. The accepted invariant
`a-gate-check-fails-what-it-cannot-read@8591711fbf84` forbids that: a
check that a gate requires fails each thing in its scope that it cannot
read, and names it. The pin check's own requirement, that an unread
declaration fails nothing, is the rule that breaks it
(`each-pin-on-main-is-on-its-dependency-channel@cb304620d069`;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@2d744bb7200c`).

## What Changes

- Each dependency description states the Package URL types of the
  identities it can declare: `cargo` declares crates and GitHub
  repositories, `nix-flake` and `devenv` GitHub repositories, the watch
  list any type.
- The check judges each declaration that it could not read. Where the
  declaration's description can declare a dependency that the binding
  names, by a `[[timber]]` or `[[git]]` entry's identity or prefix, the
  declaration is unread and fails the check: the check names it with its
  location and why, counts it as unread, and exits 1.
- A declaration whose description can declare no dependency that the
  binding names is named, as now, and fails nothing.
- The text gives each failing declaration a line of its own, and each
  other a line that says that it can declare no dependency that the
  binding names. The last line counts the unread declarations beside the
  pins held, refused and unreached. The JSON marks each unread
  declaration with whether it fails, and its counts hold `unread`.
- **BREAKING** for a consumer's gate: a checkout whose bound producer
  sits in a declaration that headwater cannot read no longer passes
  `headwater:check`.
- Record 0012 and the site's account of the check say that an unread
  declaration in the check's scope fails it.

Out of scope:

- `headwater scan` reports an unread declaration as it does now (1). A
  scan is no check of a gate, and the invariant binds a gate's check.
- A dependency description that the binding leaves out of
  `[binding] dependency_descriptions` reads no file, so its declarations
  are neither read nor unread, and the check holds none of them. This
  change judges only what a bound description could not read; a check of
  a description left out waits on a later change that the planner names.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pin-check`: the requirement that an unread declaration fails nothing
  becomes one that fails each unread declaration whose description can
  declare a dependency that the binding names, and names the rest; the
  text, the JSON and the exit count and give unread declarations.

## Impact

- `crates/headwater-core`: each description module's Package URL types,
  a lookup of them by the profile's name in `reading.rs`; the binding's
  test of whether it names a type in `config.rs`; `check.rs`'s judgement
  of each unread declaration, its counts and `Check::passed`.
- `crates/headwater`: `check.rs`'s text of an unread declaration and its
  last line.
- Tests: `crates/headwater-core/tests/check.rs`,
  `crates/headwater-core/tests/reading.rs`,
  `crates/headwater/tests/check.rs`.
- `docs/adr/0012-the-check-fails-a-pin-it-cannot-show-held-and-asks-nothing-of-an-unbound-one.md`,
  `site/src/content/docs/how-it-works.mdx`.
