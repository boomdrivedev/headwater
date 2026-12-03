# Verify: headwater-reads-every-ecosystems-dependencies

This report covers the change as `change/headwater-reads-every-ecosystems-dependencies`
held it at 47eb5e8 on 2026-12-03. The whole checks pass and OpenSpec
passes. The change is not archived: the work falls short of SHALL
clauses in the npm, mise, repository-reading and watch-list specs, and
it makes the scan-report spec untrue of the scan.

## The whole checks

`devenv shell -- moon run ':#check-fast'` ran once at 47eb5e8 and
**passed**: 27 tasks, 5 of them cached, exit 0.

| project | format | lint | typecheck | test |
|---|---|---|---|---|
| `core` | passed | passed | passed | 137 passed (118 unit, 6 `tests/reading.rs`, 13 `tests/report.rs`) |
| `lookups` | passed | passed | passed | 35 passed (8 unit, 27 `tests/lookups.rs`) |
| `cli` | passed | passed | passed | 11 passed (`tests/scan.rs`) |
| `plugin-boomdrive` | passed | passed | passed | 6 passed (`tests/capture.rs`) |
| `nix` | | passed (cached) | passed (cached) | |
| `site` | passed | passed | passed | build passed (cached) |
| `root` | passed (treefmt) | | | toolchain passed; versions and release passed (cached) |

## OpenSpec

- `openspec instructions apply --change headwater-reads-every-ecosystems-dependencies --json`:
  state `all_done`, with each of the 57 tasks of `tasks.md` done.
- `openspec validate headwater-reads-every-ecosystems-dependencies --strict`:
  `Change 'headwater-reads-every-ecosystems-dependencies' is valid`.

## The shortfalls the last verify found

Each is met at 47eb5e8, and a test asserts it:

- mise's `pipx:` tool from a repository is unread (`c2_a_pipx_tool_from_a_repository`).
- An npm or Python dependency on GitHub is pinned by its lock. A commit
  or `semver:` ref gives no tag scheme (`c1_a_commit_and_a_range_spell_no_tag`,
  and `three_a_github_dependency_is_pinned_by_its_lock` in `npm.rs` and
  `python.rs`).
- An alias in `pnpm-lock.yaml` is pinned (`c2_pnpm_lock_resolves_an_alias`).
- The npm protocol with a range alone is read (`c2_the_npm_protocol_with_a_range_alone`).
- Cargo's move names an inherited, renamed git dependency's package
  (`sixty_six_an_inherited_renamed_git_dependency`). Only a mise
  declaration's tool is put in a query (`sixty_five_a_querys_tool_is_mises`).
- A package that its workspace excludes is pinned by its own lock
  (`three_a_package_its_workspace_excludes`).
- Each `go list` has `-mod=readonly` as an argument, and Go is given no
  `GOFLAGS` (`c3_go_lists_retracted_versions_withdrawn`).
- The site names each probe (`how-it-works.mdx`).

## Each spec against the work

Each requirement and scenario of the 18 delta specs was traced through
the code again, every SHALL clause and not only the scenarios. The
following specs are met everywhere:

- `version-rules`, `python-description`, `cargo-description`, `go-description`
- `container-image-description`, `github-actions-description`, `tiers-declaration`
- `scan-report`, `release-captures`, `package-manager-lookups`
- `deps-dev-lookup`, `github-releases-lookup`, `timber-lookup`, `lookup-binding`

## What falls short

### npm-description

1. **"An npm identity": npm's `<owner>/<repo>` shorthand.** The spec
   gives `pkg:github` only to `github:` and to a git URL on `github.com`,
   and says any other "SHALL be unread". `github` (`npm.rs:249-278`)
   also reads a bare `<owner>/<repo>`. So `"cli": "acme/cli"` is read as
   `pkg:github/acme/cli`, not unread. No test shows either reading.
2. **"The move npm spells": an alias outside its range.** The spec gives
   `npm install <name>@<version>` for every version outside the range.
   For `"react": "npm:preact@^10.24.0"` and `10.25.0`, `describe_move`
   (`npm.rs:311-316`) gives `npm install react@npm:preact@10.25.0`.
   A GitHub declaration has no range, and its move
   `npm install <name>@github:<owner>/<repo>#<tag>` (`npm.rs:302-310`)
   is one the spec does not state. No test asserts either move.
3. **"The pin is the version the lockfile resolves": a lock's text that
   is no version.** `package-lock.json` in its first format
   (`package_lock.rs:40-45`) and `bun.lock` (`bun.rs:37-40`) give
   whatever the lock writes where a version goes. `locked`
   (`npm.rs:214`) then makes it a known pin, since `Rules::Semver.normal`
   leaves text it cannot read as it is. Three inputs, each pinned at text
   that is no version:
   - `"cli": "github:acme/cli#4b7bdae"`, with npm 6's
     `"cli": {"version": "github:acme/cli#4b7bdae0c1…"}`, is pinned at
     `github:acme/cli#4b7bdae0c1…`. That pin is the ref, which the spec
     says is "never its pin".
   - The same dependency in `bun.lock`,
     `"cli": ["cli@github:acme/cli#4b7bdae", {}, "acme-cli-4b7bdae"]`,
     is pinned at `github:acme/cli#4b7bdae`.
   - `"react": "npm:preact@^10.24.0"`, with npm 6's
     `"react": {"version": "npm:preact@10.24.3"}`, is pinned at
     `npm:preact@10.24.3`, not `10.24.3`.
4. **The same requirement: a GitHub dependency in `pnpm-lock.yaml`.**
   pnpm writes the importer's version of `"cli": "github:acme/cli#4b7bdae"`
   as `https://codeload.github.com/acme/cli/tar.gz/4b7bdae…`, or as
   `github.com/acme/cli/4b7bdae…` in lock version 6. Its `packages`
   entry gives `version: 1.2.0`. `resolve` (`pnpm.rs:42-51`) finds no
   `@` in the importer's version and returns none, and the `packages`
   entry is never read. So the pin is unknown ("pnpm-lock.yaml resolves
   no version for cli"), not `1.2.0`. `c2_pnpm_lock_resolves_an_alias`
   asserts that none.
5. **The same requirement: Yarn's first format and a dependency named
   `version`.** `first_format_versions` (`yarn.rs:56-67`) takes every line
   whose trimmed text starts with `version ` as the entry's version,
   whatever its indent. Take an entry `foo@^1.0.0:` with
   `  version "1.2.3"`, and beneath its `dependencies:` the line
   `    version "^0.1.2"`. `foo` is pinned at `^0.1.2`.

### mise-description

6. **"The pin is the version named, unknown for a prefix": a prerelease
   joined to the last release number.** A version of three release
   numbers is a known pin in its identity's normal spelling. `declaration`
   (`mise.rs:236-258`) counts release numbers only while each one is all
   digits. So `"pipx:black" = "24.1.0rc1"`, PEP 440's own spelling, counts
   two. It is neither one version nor a prefix, and is given
   `Pin::Unknown("pipx:black names 24.1.0rc1, not one version")` with no
   range. The pin should be `24.1.0rc1`. `python = "3.13.0rc2"` is read
   the same way. The spec's scenario passes only because it writes
   `24.1.0-rc1`.

### repository-reading

7. **"The bound dependency descriptions": a bound description that finds
   no file.** The spec reads a reading by "every dependency description
   the binding names". The test of a file the checkout tracks applies only
   where the binding leaves the list out. `read_repository`
   (`reading.rs:90-97`) names a bound description only where it found a
   file. Take `[binding] dependency_descriptions = ["npm", "watch-list"]`
   in a checkout that tracks `package.json` and no
   `.config/headwater-watch.toml`: the reading names `npm` alone. The
   comment on `Reading::descriptions` (`reading.rs:52-54`) gives the
   spec's reading.

### watch-list-description

8. **"An entry that misnames is unread": "Every other entry SHALL be
   read".** The spec gives three reasons for an unread entry: a `purl`
   that is not a Package URL without a version, a missing `name` or
   `pin`, and a key the file does not define. The code makes two other
   kinds of entry unread:
   - An entry with `upstream = "https://github.com/acme/tools"`, or
     `upstream = "acme"`, is unread, "its upstream … is not
     <owner>/<repo>" (`watch.rs:121-124`).
   - An optional key of the wrong type, such as `calendar = "yes"` or
     `tag_prefix = 5`, is unread through `Entry::deserialize`
     (`watch.rs:111`).

### scan-report, a requirement the change does not modify

9. **"Each dependency says how it was read".** `openspec/specs/scan-report/spec.md`
   says a dependency is unread "where a lookup was not reached, its newer
   releases then null". This change asks several lookups for one identity:
   a package manager beside GitHub's releases (`scan.rs:97-115`). Design's
   Risks says that where mise refuses, "GitHub's releases still answer
   for it". In that case `report.rs:283-291` marks the dependency unread,
   but `report.rs:368` still gives its newer releases, since another
   lookup listed them. The capture adapter then offers a capture for
   each. The code at `report.rs:368` is the same on main, but there each
   identity was asked of one lookup, so a partly answered dependency could
   not happen. The change needs a MODIFIED delta of this requirement, or
   the code must give null there.

## Where the spec reads either way

- **python-description, the pin:** a `uv.lock` that resolves two versions
  of `numpy` (a fork by markers), beside `numpy==1.26.4`. The pin is
  unknown, "resolves numpy to several versions" (`python.rs:331-337`).
  The `==` version is never consulted.
- **package-manager-lookups, "A package manager that does not run":** in
  a scan, `ask` (`scan.rs:148`) does not ask a lookup whose probe
  failed. That lookup's words, "not found" or "its probe failed", then
  reach no report. The lookup itself says them, as the scenarios ask.
- **version-rules:** a lookup's `false` prerelease mark outweighs the
  version's own rules (`report.rs:396-406`). A `pkg:pypi` identity whose
  GitHub upstream lists `v2.0.0rc1` unmarked is then no prerelease.

## Clauses no test asserts

The code does each of these; no test shows it. None of the tests named
here changed since the last verify.

- **version-rules, "A tag of a PyPI identity's upstream":** that GitHub's
  `2.0.0rc1` and the Python index's are one release.
- **tiers-declaration, "A misspelt description":** that the tiers
  declaration is then read as no file.
- **npm-description, "Inside and outside the range":**
  `sixty_six_inside_and_outside_the_range` passes `inside` by hand.
- **github-actions-description, "A full version, a major tag and a
  commit":** that the reason names the commit's SHA.
- **package-manager-lookups, "An index from the environment":** that
  `environment_index` reads the process's environment.
- **release-captures, "Two newer releases of sluice":** the source
  `release` is asserted only for `0.97.5`.
