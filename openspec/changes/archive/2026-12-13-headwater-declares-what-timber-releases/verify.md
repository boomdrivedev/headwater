# Verify: headwater-declares-what-timber-releases

The work on `change/headwater-declares-what-timber-releases` at `20946d3`,
cut from `bolt/headwater-publishes-through-timbers-action` at `18e21ff`,
holds the change: the gate's checks pass, every task is done, the change
is valid, and each requirement and scenario of its spec `versioning` is
met. The change is ready to archive.

## The gate's checks

`sluice exec bolt/headwater-publishes-through-timbers-action`, run once,
with no command, ran the checks the repository names for what the head
touched: the `check-static` layer of each project it affects.

> Tasks: 23 completed. passed: 22 tasks. recorded 22 results under their
> keys for 20946d3

| project | tasks, each passed |
|---|---|
| `core` | format, lint, typecheck |
| `lookups` | format, lint, typecheck |
| `store` | format, lint, typecheck |
| `cli` | format, lint, typecheck |
| `plugin-boomdrive` | format, lint, typecheck |
| `nix` | lint, typecheck |
| `site` | format, lint, typecheck (`site:install` ran as their dependency) |
| `root` | format, licenses |

`root:release` and `root:release-cases` are `check-fast`, so no gate runs
them (record 0004). They are the checks that the spec's scenarios name,
so this stage ran them by hand to observe the scenarios:

| task | outcome |
|---|---|
| `root:release` | passed: `release: .config/timber.toml declares headwater as one component that packs no output, with the prefix v and cliff.toml's bump, over the 5 members of the workspace, its manifest and lock, the flake and its lock, and what flake.nix reads: .prototools, Cargo.lock` |
| `root:release-cases` | passed: `release-cases: check-release.sh passes the tree and fails each break, naming it, in 22 cases` |

`treefmt --ci` over `check-release.sh`, `check-release-cases.sh`,
`.config/timber.toml`, `.moon/workspace.yml` and `moon.yml`: 5 files,
0 changed.

## OpenSpec

- `openspec instructions apply --change headwater-declares-what-timber-releases --json`:
  `state: all_done`, 6 of 6 tasks complete, 0 remaining.
- `openspec validate headwater-declares-what-timber-releases --strict`:
  `Change 'headwater-declares-what-timber-releases' is valid`.

## The tasks against the work

| task | what holds |
|---|---|
| 1.1 | `check-release.sh [<root>]` reads the three TOML files by `builtins.fromTOML`, offline and read-only against a dummy store, with nix's configuration and caches in a scratch folder under `${SLUICE_TMP:-${TMPDIR:-/tmp}}` removed on exit; it reads `flake.nix`'s `./<path>` names outside comments; each finding is one line `release: <file>: <what>` and exit 1. `moon.yml` runs it as `root:release` with the inputs, tag, option and comment the task gives. |
| 1.2 | `.config/timber.toml` declares one `[[component]]`, `headwater`, `outputs = []`, decision 2's seven paths in its order, `prefix = "v"`, no `projections` and no `[build.outputs]`, and `[version]` with `features_always_bump_minor = true` and `breaking_always_bump_major = false`. Its comments name the claims the task lists. |
| 1.3 | `check-release-cases.sh` runs `check-release.sh` over 22 scratch folders: the tree as it lands, and each break the spec's scenarios give. `moon.yml` runs it as `root:release-cases` with the inputs, tag, option and comment the task gives. |
| 1.4 | `CLAUDE.md`'s `check-fast` row and `.moon/workspace.yml`'s head comment name timber's policy for headwater and its cases. |
| 1.5 | `CLAUDE.md`'s "Releases" section says what `.config/timber.toml` declares, that `root:release` holds it, and that main's job adds its signer. |
| 1.6 | `docs/adr/0018-headwater-is-one-timber-component-over-what-its-package-is-built-from.md` has `number: 18`, its title, `status: proposed`, the date and the decision-makers; its status line names the Boom decision `headwater-is-one-timber-component-over-what-its-package-is-built-from@67563b8b6c30`; its outcome is D1 to D6. |

## The spec against the work

### timber's policy declares headwater as one component

| scenario | met by |
|---|---|
| The policy as it lands | `root:release` passes over the tree. |
| A policy that is not one component of no output | `root:release-cases` plants each of the 8 breaks (no policy, not TOML, a second component, the name `cli`, an output, `projections`, `[build.outputs]`, `prefix = "headwater-v"`); `check-release.sh` exits 1 over each and names `.config/timber.toml` and the break. |

### The component's paths are what headwater's package is built from

| scenario | met by |
|---|---|
| The paths as they land | `root:release` passes; the 5 members, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock` and `.prototools` each lie under a path. |
| Paths that leave out what the package is built from | The cases without `crates/**`, `plugins/**`, `.prototools` and `flake.lock` each fail, naming the member or the file that no path holds. |
| A build that reads more than the paths hold | The cases with a member `tools/extra` and a flake that reads `./nix/extra.nix` each fail, naming `tools/extra` or `nix/extra.nix`. |
| A path that holds what the package is not built from | The cases with `site/**`, `openspec/**` and `**` added each fail, naming the path. |

### timber's policy gives headwater's bump

| scenario | met by |
|---|---|
| The bump as it lands | `.config/timber.toml`'s `[version]` and `cliff.toml`'s `[bump]` each give `features_always_bump_minor = true` and `breaking_always_bump_major = false`; `root:release` passes. |
| Another bump | The cases with no `[version]`, `breaking_always_bump_major = true`, `features_always_bump_minor = false`, and `cliff.toml`'s `breaking_always_bump_major = true` each fail, naming the file, the table and the key. |

## Findings

None. The delta's three requirements are ADDED to `versioning`, whose
three requirements have other names, so the archive adds them beside
those.
