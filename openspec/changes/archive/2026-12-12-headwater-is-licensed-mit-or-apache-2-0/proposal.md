## Why

Each tool of the family is licensed MIT OR Apache-2.0, and each user
chooses one of the two licenses
(`each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`). headwater's
tree holds the MIT license alone, under a copyright line that names
agentplot, which is not a legal person
(`each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`). A
contribution comes in with a Developer Certificate of Origin sign-off
(`a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2`), and no
file of headwater's says so. And no gate reads the licenses of the
crates that headwater's build takes, so a crate under GPL-3.0, or a
crate with no license, could bind headwater's license unseen
(`a-tools-dependencies-leave-its-license-free@76620f367e51`).

boom made the same change first, and boomdrive's follows it; this
change takes boom's two license files, its `deny.toml` list and its
cargo-deny release. The license check is a task of its own,
`root:licenses`, over the whole workspace, as boomdrive's is, rather
than a second command in each crate's `lint`, which runs clippy alone:
one task holds one check (`one-task-per-check@1c550fb50c1d`), and
`Cargo.lock` and `deny.toml` are the root's files.

## What Changes

- `LICENSE` becomes `LICENSE-MIT`, with the line `Copyright (c) 2026
  MadSwan LLC`, 2026 the year of the tree's first commit, and
  `LICENSE-APACHE` holds the Apache License, Version 2.0, as the Apache
  Software Foundation gives it. Both are boom's files byte for byte.
  `treefmt.nix` excludes both by name.
- Each manifest states `MIT OR Apache-2.0`: the Cargo workspace's
  `license`, which each of the five crates already takes with
  `license.workspace = true`; the `meta.license` of the flake's package
  `headwater`, with `mit` and `asl20`; and the `license` of
  `site/package.json`.
- The README's license section names the two licenses and MadSwan LLC,
  and `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1
  and `git commit -s`.
- cargo-deny, which the gates may use
  (`the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`), reads
  the license of each crate that the workspace's build resolves, for
  every target and every feature, dev-dependencies among them, against
  the list that `deny.toml` holds. `root:licenses` runs it with
  `--locked`, tagged `check-fast` and `check-static`, so the gate fails
  a crate whose license is not on the list, or which has none. It runs
  without `--offline`: cargo-deny reads every target's crates, and a
  host whose Cargo cache lacks one, a crate that only Windows takes say,
  fetches it by the checksum `Cargo.lock` holds, as `cargo check` fetches
  what it builds. devenv.nix pins cargo-deny 0.20.2, and `root:toolchain`
  holds it to its pin (`tools-at-their-pinned-versions@274efe1244ff`).
- LiveStore's crates, from afterthought/livestore-contrib at the revision
  boom takes too, name no license in their manifests. Their repository's
  `LICENSE` is Apache-2.0, and `deny.toml` clarifies each by that file,
  as boom's does.
- `version-ranges` 0.1.3, which `pep440_rs` and `pep508_rs` take and
  the binary links, is MPL-2.0. MPL-2.0 is a copyleft on each of its
  files alone and lets a larger work carry its own license (its section
  3.3), so it leaves headwater free to be MIT OR Apache-2.0: the
  invariant names a strong copyleft, such as GPL-3.0, as what binds a
  binary. `deny.toml` allows MPL-2.0 for that crate alone, by name, and
  its list stays boom's, so a second crate under MPL-2.0 fails the gate
  until a change names it. Record 0009 holds the choice.

Out of scope, waiting on no later change:

- The site's packages: they build its pages and are no part of
  headwater's binary or its plugin.
- `.claude/skills/openspec-*`, OpenSpec's own skills as the pinned
  OpenSpec writes them, keep the `license: MIT` OpenSpec gives them.
- A notice of each dependency's license beside the released binaries:
  no tool of the family ships one, and no claim asks for it.

## Capabilities

### New Capabilities

- `dependency-licenses`: the gate fails a crate of headwater's build
  whose license would bind headwater's.

### Modified Capabilities

None.

## Impact

- `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`, `CONTRIBUTING.md`,
  `CLAUDE.md`, `docs/adr/0009-version-ranges-mpl-2-0-leaves-headwater-free.md`.
- `Cargo.toml`, `flake.nix`, `site/package.json`.
- `deny.toml`, `moon.yml`, `.moon/workspace.yml`, `devenv.nix`,
  `check-toolchain.sh`, `treefmt.nix`.
- No change to headwater's behavior, its reports, its captures or its
  store.
