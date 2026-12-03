---
number: 3
title: A package manager runs from the checkout in the asker's environment, and headwater enters no shell
status: proposed
date: 2026-12-03
decision-makers:
- the design of the change headwater-reads-every-ecosystems-dependencies, its decision D4
- that change's code stage
---

# A package manager runs from the checkout in the asker's environment, and headwater enters no shell

Status: proposed, until the user has seen it as a record. The choice is
the design's (D4); its words here are the code stage's.

Deciders: the design of the OpenSpec change
`headwater-reads-every-ecosystems-dependencies`, decision D4. The change's
code stage, which writes it as a record.

Sources: boomdrivedev/blueprints `design/headwater/requirements.md`, its
clauses 5, 37, 38 and 65 and its profile C.3; weir's `weir-bounded` at
`4b7bdae`, the family's limit for a try of a call to a remote.

## Context and problem statement

C.3 names each ecosystem's package manager as a release lookup, run "in
the repository's own shell" only where entering that shell writes
nothing in the checkout (5). 65 lets a lookup run on the asker's host and
read the checkout, so a package manager sees the registries the
repository is configured for, private ones among them. A repository's
shell is often devenv's, a flake's `nix develop`, direnv's or one mise
activates. Entering `devenv shell` or `nix develop` builds, and writes
`.devenv` or `.direnv` state beside the checkout.

## Considered options

1. headwater enters the repository's shell itself, `devenv shell --` or
   `nix develop -c`, before each command.
2. headwater runs each command with the checkout as its working
   directory and its own environment as given, entering no shell.
3. headwater runs each command from a scratch directory outside the
   checkout.

## Decision outcome

Option 2. Each package manager's read-only command (`npm view`, `go
list -m`, `mise ls-remote`) runs with the checkout as its working
directory and the asker's environment as given, which is the
repository's shell wherever the asker works in it: direnv, devenv or a
mise-activated session. Each runs in a process group of its own through
`weir_bounded::output`, at `weir_bounded::TRY_FOR`, and a command not
found on the asker's path answers for none of its identities, so
deps.dev answers for them.

Option 1 is not taken: entering the shell builds and writes state beside
the checkout, which C.3's condition and 5 forbid. Option 3 is not taken:
a command run outside the checkout reads none of the repository's own
configuration, its `.npmrc`, its `mise.toml`, its `go.mod`, and so asks
registries other than the ones the repository is configured for (65).

### Consequences

- A scan run outside the repository's shell asks the package manager
  the asker's own environment has, or finds none and falls back to
  deps.dev.
- `go list` in a module whose `go` line asks for a newer toolchain may
  download one; that writes only Go's own cache, outside the checkout
  (5).
- `mise` refuses a `mise.toml` it does not trust: the identity is
  unreached with mise's words, and GitHub's releases still answer for it.
- headwater's rules are not written yet. When plan step H2 writes
  `docs/architecture/core.md`, its rule for the lookups cites this
  record.
