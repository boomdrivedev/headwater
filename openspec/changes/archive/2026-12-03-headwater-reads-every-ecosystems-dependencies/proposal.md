# Proposal

## Why

headwater's first version reads one dependency description, the Nix
flake, so a repository that declares its packages through npm, Python,
Cargo, Go, mise, GitHub Actions, a Dockerfile or a watch list is reported
as depending on nothing (1, 40, C.2). This change reads every dependency
description of C.2, and finds each dependency's releases through its own
ecosystem's package manager, or through deps.dev where no package manager
runs for it (C.3, 65), so the report holds what the repository's authors
chose in every ecosystem headwater supports.

## What Changes

- **Every dependency description of C.2.** npm, Python, Cargo, Go, mise,
  GitHub Actions, container images and the watch list, beside the Nix
  flake. Each reads its declarations from the repository state as it
  stands, with the identity C.2 gives, the pin its lockfile resolves or
  its declaration names, its range, label, tag scheme and claims where it
  states them, and every declaration it cannot read named unread with the
  reason (1, 2, 3, 40, 53). A lockfile that does not parse makes the
  dependencies it would pin unread (C.2).
- **The move each ecosystem spells.** Each description names the move to
  a version as its ecosystem spells it, or none, and the Boomdrive
  plugin's capture carries it in its offer (66, C.2, section 9).
- **The version rules of each ecosystem.** The order, the level, the
  prerelease mark and the normal spelling are read by the dependency's own
  rules: Semantic Versioning for npm, Cargo, Go's modules and GitHub tags
  that parse; PEP 440 for PyPI; a calendar version field by field where
  the tag scheme says so. A range is read as its ecosystem writes it (6,
  45, 56, 70, C.1, C.3).
- **Each ecosystem's package manager as a release lookup.** `npm view`,
  `go list -m`, `mise ls-remote`, and the configured index for Python and
  Cargo, each run read-only with the checkout as its working directory,
  in the asker's environment, and each run bounded by the family's limit
  for a call to a remote (37, 38, 65, C.3).
- **deps.dev as a release lookup.** It answers, with no key, for an npm,
  PyPI, Cargo, Go, Maven, NuGet or RubyGems identity that no package
  manager answers for, and declines one that a package manager answers
  for (39, C.3).
- **Which lookups answer for each identity.** timber alone where the
  binding names it; otherwise the package manager of the identity's
  ecosystem where one runs, else deps.dev; and GitHub's releases for every
  `pkg:github` identity and every identity whose declaration states an
  upstream repository on GitHub (51, 68, C.3).
- **A watch-list entry's capture keeps its label's key**,
  `release/<label>/<version>` (section 9).

Out of scope, each waiting on a later change of plan step H5 or H4 in
boomdrivedev/blueprints `design/capture/plan.md`:

- Advisories and the OSV lookup (A.4, C.5): the sibling change of this
  bolt, `headwater-reports-security-warnings-against-what-a-repository-holds`.
- **locate** through a registry's link (68, C.3), and so the GitHub
  release notes of a dependency whose declaration states no upstream on
  GitHub; the changelog notes lookup, and `npm diff` as read-changes
  (C.4): a later change of H5.
- ecosyste.ms and a registry's own API as release lookups (C.3): a later
  change of H5. A container image is known to no lookup until then (58).
- The held state and the store, due tiers and cadence, acknowledgements,
  and briefs (A.3, A.5, A.6, A.7, C.6): a later change of H4.

## Capabilities

### New Capabilities

- `version-rules`: the order, the level, the prerelease mark, the normal
  spelling and the range, by the rules of the dependency's ecosystem.
- `npm-description`: `package.json` declarations pinned by the lockfile
  beside them, with their ranges and moves.
- `python-description`: `pyproject.toml` and `requirements*.txt`
  declarations pinned by `uv.lock`, `poetry.lock` or `==`.
- `cargo-description`: `Cargo.toml` declarations of every workspace member
  pinned by `Cargo.lock`.
- `go-description`: `go.mod` requirements not marked indirect.
- `mise-description`: `mise.toml` and `.tool-versions` tools.
- `github-actions-description`: `uses:` in `.github/workflows`.
- `container-image-description`: `FROM` in a Dockerfile.
- `watch-list-description`: a file of entries naming each dependency's
  Package URL, label, upstream, tag scheme, pin and claims.
- `package-manager-lookups`: npm, Go, mise and the configured Python and
  Cargo indexes as release lookups, run read-only and bounded.
- `deps-dev-lookup`: deps.dev's versions and dates for identities no
  package manager answers for.
- `lookup-binding`: which release lookups the binding gives each identity.

### Modified Capabilities

- `repository-reading`: a reading is made by every description of C.2
  that recognises a file the checkout tracks, not by the Nix flake alone.
- `scan-report`: newer, level and range marks follow the dependency's own
  version rules, not Semantic Versioning alone; a dependency one lookup
  leaves unreached gives the newer releases another lookup listed.
- `timber-lookup`: the requirement that gave each identity one lookup now
  says only that timber alone answers what the binding names for it;
  `lookup-binding` gives every other identity its lookups.
- `github-releases-lookup`: it also answers for an identity whose
  declaration states an upstream repository on GitHub.
- `tiers-declaration`: the binding names the dependency descriptions by
  their profiles' names.
- `release-captures`: a watch-list entry's key, and the move in the offer.

## Impact

- `crates/headwater-core`: the version rules, the eight new descriptions
  and their moves, the reading's discovery of files, and the derivation's
  use of each identity's rules. New dependencies: PEP 440 and requirement
  parsing, npm's range grammar, and a YAML reader.
- `crates/headwater-lookups`: the package-manager lookups and deps.dev,
  behind a command seam and an HTTP seam that the tests replay; new
  dependencies `weir-bounded`, at the weir revision the workspace pins,
  and an HTTP client.
- `crates/headwater`: the lookups each identity is asked of.
- `plugins/boomdrive`: the watch-list key and the move fact.
- The README, CLAUDE.md, the site's roadmap and how-it-works pages, and
  one decision record.
