# Verify: headwater-reads-every-ecosystems-dependencies

This report covers the change as `change/headwater-reads-every-ecosystems-dependencies`
held it at 871d8f3 on 2026-12-03. That is after the merge of
`bolt/headwater-reads-and-reports-every-ecosystem` at e387305, where
headwater-reports-security-warnings-against-what-a-repository-holds had
landed OSV's advisories. The whole checks pass and OpenSpec passes. The
work meets every requirement and scenario of the change's 18 delta specs,
beside the specs the bolt landed. The change is archived.

## The whole checks

`devenv shell -- moon run ':#check-fast'` ran once at 871d8f3 and
**passed**: 27 tasks, 24 of them cached, exit 0.

| project | format | lint | typecheck | test |
|---|---|---|---|---|
| `core` | passed | passed | passed | 155 passed (126 unit, 7 `tests/reading.rs`, 22 `tests/report.rs`) |
| `lookups` | passed | passed | passed | 44 passed (8 unit, 36 `tests/lookups.rs`) |
| `cli` | passed | passed | passed | 14 passed (`tests/scan.rs`) |
| `plugin-boomdrive` | passed | passed | passed | 8 passed (`tests/capture.rs`) |
| `nix` | | passed | passed | |
| `site` | passed | passed | passed | build passed |
| `root` | passed (treefmt) | | | toolchain, versions and release passed |

## OpenSpec

- `openspec instructions apply --change headwater-reads-every-ecosystems-dependencies --json`:
  state `all_done`, with each of the 67 tasks of `tasks.md` done.
- `openspec validate headwater-reads-every-ecosystems-dependencies --strict`:
  `Change 'headwater-reads-every-ecosystems-dependencies' is valid`.
- `openspec archive headwater-reads-every-ecosystems-dependencies --yes`
  ran first in a scratch copy of `openspec/`. It applied 68 added,
  8 modified and 1 renamed requirement. `openspec validate --specs --strict`
  then passed each of the 22 specs.

## The change beside OSV's advisories

The bolt's change modified `scan-report`, `release-captures`,
`tiers-declaration` and `command-line`, and added `osv-advisory-lookup`.
This change modifies requirements of `scan-report` and `release-captures`
as well. Each modified requirement replaces the whole of the
requirement. The scratch archive removes none of the bolt's text and none
of its scenarios:

- **scan-report, "Each dependency says how it was read".** The delta
  carries the bolt's wording, "a release lookup or advisory lookup asked
  was not reached", and its scenario "An unreached advisory lookup". It
  adds that the newer releases are those that the release lookups listed,
  and null where none listed it. `report.rs` `dependency_report` derives
  exactly this. An `AdvisoriesStatus::Unread` reason joins the unreached
  release lookups' reasons. `newer` is null only where no release lookup
  listed the dependency. `sixteen_a_lookup_unreached_beside_one_that_lists`
  asserts the release side, and the bolt's tests assert the advisory side.
  The cli test `advisories unread: osv: HTTP 503` and the boomdrive test
  `an unreached advisory lookup fails its dependency and keeps its
  captures` are among those tests.
- **scan-report, "Every release has a level from the two versions
  alone".** The level comes from the dependency's own version rules, and
  it still is never read "from notes, a date or an advisory".
- **release-captures, "One capture per newer release".** The bolt's
  requirements on each capture's `advisories` fact stand as the bolt wrote
  them.

The merge resolutions in `report.rs`, `seams.rs`, `config.rs`, `lib.rs`,
`scan.rs` and `headwater-lookups/src/lib.rs` keep both changes whole:

- A scan's `Lookups` carries OSV's transport beside the package managers'
  runner, the HTTP client and the Python index.
- `ask` asks the release lookups as `lookups_for` gives them.
- `ask_advisories` asks OSV about each known pin of each dependency of
  `npm`, `pypi`, `cargo`, `golang`, `maven`, `nuget` or `gem` identity.
  This change reads more of these dependencies now, and OSV is asked
  about each of them.
- The advisories' pins are ordered by the dependency's own `Rules`, as
  its releases are.
- This change's record is renumbered
  `docs/adr/0003-a-package-manager-runs-from-the-checkout-in-the-askers-environment.md`.
  No file names its old number. `CLAUDE.md`'s "record 0002" is the OSV
  record, as it should be.

## Each spec against the work

Since the last trace of this change, its code changed only in the
merge's resolutions above. Each requirement and scenario of the specs
those files serve was traced through them again: `scan-report`,
`release-captures`, `tiers-declaration`, `lookup-binding`,
`package-manager-lookups`, `deps-dev-lookup`, `github-releases-lookup`,
`timber-lookup` and `version-rules`. Every other spec's code is as it was
traced before, and so its findings hold. Each of the 18 specs is met:

- `version-rules`, `npm-description`, `python-description`, `cargo-description`
- `go-description`, `mise-description`, `container-image-description`
- `github-actions-description`, `watch-list-description`, `tiers-declaration`
- `repository-reading`, `scan-report`, `release-captures`
- `package-manager-lookups`, `deps-dev-lookup`, `github-releases-lookup`
- `timber-lookup`, `lookup-binding`

## Where the spec reads either way

- **python-description, the pin:** a `uv.lock` resolves two versions of
  `numpy` (a fork by markers), beside `numpy==1.26.4`. The pin is
  unknown, "resolves numpy to several versions" (`python.rs:333`). The
  `==` version is never consulted.
- **package-manager-lookups, "A package manager that does not run":** in
  a scan, `ask` (`scan.rs:235-239`) does not ask a lookup whose probe
  failed. That lookup's words, "not found" or "its probe failed", then
  reach no report. The lookup itself says them, as the scenarios ask.
- **version-rules:** a lookup's `false` prerelease mark outweighs the
  version's own rules (`report.rs:618-623`). Take a `pkg:pypi` identity
  whose GitHub upstream lists `v2.0.0rc1` and does not mark it. That
  release is then no prerelease.
- **mise-description, the pin:** `1.2rc1` has fewer than three release
  numbers and a prerelease joined to the last one, so it is not a
  release-number prefix. Its pin is unknown, "names 1.2rc1, not one
  version", and it has no range (`mise.rs:263-268`). The spec's "a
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
