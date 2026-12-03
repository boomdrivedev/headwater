# Verify: headwater-reads-every-ecosystems-dependencies

This report covers the change as `change/headwater-reads-every-ecosystems-dependencies`
held it at 88f740f on 2026-12-03. The whole checks pass, OpenSpec
passes, and the work meets every requirement and scenario of the change's
18 delta specs. The change is archived.

## The whole checks

`devenv shell -- moon run ':#check-fast'` ran once at 88f740f and
**passed**: 27 tasks, 8 of them cached, exit 0.

| project | format | lint | typecheck | test |
|---|---|---|---|---|
| `core` | passed | passed | passed | 146 passed (125 unit, 7 `tests/reading.rs`, 14 `tests/report.rs`) |
| `lookups` | passed | passed | passed | 35 passed (8 unit, 27 `tests/lookups.rs`) |
| `cli` | passed | passed | passed | 11 passed (`tests/scan.rs`) |
| `plugin-boomdrive` | passed | passed | passed | 6 passed (`tests/capture.rs`) |
| `nix` | | passed (cached) | passed (cached) | |
| `site` | passed (cached) | passed (cached) | passed (cached) | build passed (cached) |
| `root` | passed (treefmt) | | | toolchain passed; versions and release passed (cached) |

## OpenSpec

- `openspec instructions apply --change headwater-reads-every-ecosystems-dependencies --json`:
  state `all_done`, with each of the 66 tasks of `tasks.md` done.
- `openspec validate headwater-reads-every-ecosystems-dependencies --strict`:
  `Change 'headwater-reads-every-ecosystems-dependencies' is valid`.
- `openspec archive headwater-reads-every-ecosystems-dependencies --yes`,
  run first in a scratch copy of `openspec/`, applied 68 added, 8 modified
  and 1 renamed requirement, and `openspec validate --specs --strict`
  then passed each of the 21 specs.

## The shortfalls the last verify found

Each is met at 88f740f. Where the code was right and the spec silent, the
spec now says what the code does; each is asserted by a test that ran
and passed:

- **npm, "A dependency on GitHub".** npm's `<owner>/<repo>` shorthand is
  `pkg:github/<owner>/<repo>`, in its own requirement
  (`c2_npms_github_shorthand`).
- **npm, "The move npm spells".** An alias outside its range moves by
  `npm install <name>@npm:<package>@<version>`, and a dependency on
  GitHub by `npm install <name>@github:<owner>/<repo>#<tag>`; an alias
  inside its range is `npm update` (`sixty_six_an_alias_and_a_dependency_on_github`,
  each `inside` given by the range's own grammar).
- **npm, "The pin is the version the lockfile resolves".**
  - A lock's text where a version goes is a pin only where it is a
    version (`npm.rs` `locked`). A first-format `package-lock.json`'s
    alias is pinned at the version after its package's name. A git ref in
    the first format or in `bun.lock` is an unknown pin, "names no version
    for cli" (`three_a_lock_that_names_no_version`).
  - A dependency on GitHub in `pnpm-lock.yaml` is pinned at its
    `packages` entry's version, in lock versions 9 and 6
    (`c2_pnpm_lock_resolves_a_github_dependency`).
  - A first-format `yarn.lock` entry's version is read from its own
    fields alone, never from a dependency named `version` beneath it
    (`c2_yarn_v1_a_dependency_named_version`).
- **mise, "The pin is the version named, unknown for a prefix".**
  `24.1.0rc1` and `3.13.0rc2` give three release numbers and a known pin;
  `22.1` stays a prefix (`c1_a_prerelease_joined_to_its_last_release_number`).
- **repository-reading, "The bound dependency descriptions".** A bound
  description that finds no file is named by the reading
  (`sixty_seven_a_bound_description_that_finds_no_file`).
- **watch-list, "An entry that misnames is unread".** The spec gives an
  `upstream` that is not `<owner>/<repo>` and a key of the wrong type
  among its reasons, and the reason names the key
  (`one_an_upstream_and_a_key_of_the_wrong_type`).
- **scan-report, "Each dependency says how it was read".** The change
  carries a MODIFIED delta: a dependency that one lookup leaves unreached
  is unread with that lookup's reason. It gives the newer releases that
  another lookup listed, and null where no lookup listed it
  (`sixteen_a_lookup_unreached_beside_one_that_lists`). This is what
  `report.rs` derives. The capture adapter gives one capture for each of
  those releases and one failure for the unread dependency, as the
  release-captures spec says.

## Each spec against the work

The code changed since the last verify only in `npm.rs`, `npm/`,
`mise.rs`, `reading.rs` and `watch.rs`. Each requirement and scenario of
the npm, mise, repository-reading, watch-list and scan-report deltas
was traced through that code again, and so was each spec those files
serve. Every other spec's code is as the last verify traced it, so its
findings hold. Each of the 18 specs is met:

- `version-rules`, `npm-description`, `python-description`, `cargo-description`
- `go-description`, `mise-description`, `container-image-description`
- `github-actions-description`, `watch-list-description`, `tiers-declaration`
- `repository-reading`, `scan-report`, `release-captures`
- `package-manager-lookups`, `deps-dev-lookup`, `github-releases-lookup`
- `timber-lookup`, `lookup-binding`

## Where the spec reads either way

- **python-description, the pin:** a `uv.lock` resolves two versions of
  `numpy` (a fork by markers), beside `numpy==1.26.4`. The pin is
  unknown, "resolves numpy to several versions" (`python.rs:331-337`).
  The `==` version is never consulted.
- **package-manager-lookups, "A package manager that does not run":** in
  a scan, `ask` (`scan.rs:148`) does not ask a lookup whose probe
  failed. That lookup's words, "not found" or "its probe failed", then
  reach no report. The lookup itself says them, as the scenarios ask.
- **version-rules:** a lookup's `false` prerelease mark outweighs the
  version's own rules (`report.rs:396-406`). Take a `pkg:pypi` identity
  whose GitHub upstream lists `v2.0.0rc1` and does not mark it. That
  release is then no prerelease.
- **mise-description, the pin:** `1.2rc1` has fewer than three release
  numbers and a prerelease joined to the last one, so it is not a
  release-number prefix. Its pin is unknown, "names 1.2rc1, not one
  version", and it has no range (`mise.rs:236-270`). The spec's "a
  version of fewer, a prefix" does not say whether such a version is a
  prefix.
- **npm-description, the move of a dependency on GitHub with no tag
  scheme:** its ref is a commit or a `semver:` range, so it takes the
  default scheme, prefix `v`. For `github:acme/cli#4b7bdae` it moves by
  `npm install cli@github:acme/cli#v1.3.0`. The spec says only "the tag
  its tag scheme spells".

## Clauses no test asserts

The code does each of these, but no test shows it:

- **version-rules, "A tag of a PyPI identity's upstream":** that GitHub's
  `2.0.0rc1` and the Python index's are one release.
- **tiers-declaration, "A misspelt description":** that the checkout is
  then read as if no `.config/headwater.toml` stood. `config.rs` asserts
  only the refusal.
- **npm-description, "Inside and outside the range":**
  `sixty_six_inside_and_outside_the_range` passes `inside` by hand.
- **github-actions-description, "A full version, a major tag and a
  commit":** that the reason names the commit's SHA.
- **package-manager-lookups, "An index from the environment":** that
  `environment_index` reads the process's environment.
- **release-captures, "Two newer releases of sluice":** the source
  `release` is asserted only for `0.97.5`.
