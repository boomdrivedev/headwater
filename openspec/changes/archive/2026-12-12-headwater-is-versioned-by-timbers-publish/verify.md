# Verify

The verify stage of `headwater-is-versioned-by-timbers-publish`, on
`change/headwater-is-versioned-by-timbers-publish` at `b5e42aa`, cut from
`bolt/headwater-is-released-by-timbers-publish` at `9c1786a`, on
2026-12-12.

The work holds: the gate's checks pass, every task is done, the change
is valid under `--strict`, and each requirement and scenario of its
specs is met.

## The gate's checks

`sluice exec bolt/headwater-is-released-by-timbers-publish`, run once
with no command after it, ran the checks that the worktree's changes
affect since `9c1786a`: `passed: 21 tasks`, recorded under their keys for
`b5e42aa`.

| project | tasks |
|---|---|
| `core` | format, lint, typecheck |
| `lookups` | format, lint, typecheck |
| `store` | format, lint, typecheck |
| `cli` | format, lint, typecheck |
| `plugin-boomdrive` | format, lint, typecheck |
| `nix` | lint, typecheck |
| `site` | format, lint, typecheck |
| `root` | format |

## OpenSpec

- `openspec instructions apply --change headwater-is-versioned-by-timbers-publish --json`:
  `"state": "all_done"`, tasks 1.1 to 3.7 all `"done": true`.
- `openspec validate headwater-is-versioned-by-timbers-publish --strict`:
  `Change 'headwater-is-versioned-by-timbers-publish' is valid`.

## Requirements and scenarios

Each test below was run by name through its project's `test-files`
task, and each passed.

### versioning

**No file of the tree carries headwater's version.**

- *Cargo reads the workspace*: `cargo metadata --format-version 1
  --no-deps --locked` succeeds and gives `headwater-core`,
  `headwater-lookups`, `headwater-store`, `headwater` and
  `headwater-boomdrive` each `0.0.0`. No `version` line stands in
  `Cargo.toml` or a crate's manifest, and `Cargo.lock` does not differ
  from the bolt's.
- *The flake's package*: `nix eval --raw .#default.name` prints
  `headwater`, and `nix eval .#default.version` fails: the flake does
  not provide `packages.aarch64-darwin.default.version`.

**The binary names its revision and its build.**

- *The version line* and *The short flag*:
  `the_binary_names_its_revision_and_its_build`
  (`crates/headwater/tests/scan.rs`) passes. `src/main.rs` gives clap
  `version = VERSION_LINE`, built of `HEADWATER_REVISION` and
  `HEADWATER_BUILD`, and `build.rs` takes `HEADWATER_REVISION` where it
  is not empty, else the checkout's HEAD, else `unknown`.
  `git grep CARGO_PKG_VERSION -- crates plugins` prints nothing.
- *A build of the flake*: `nix build .#default` from `b5e42aa` gives a
  binary whose `--version` prints `headwater revision
  b5e42aa957d2fd37ab20d0d0e8999745ba76980f, built by rustc 1.99.1
  (58cf8f9c3 2026-10-13) for aarch64-apple-darwin`, the commit it was
  built from.

**The tree makes no version, no tag and no release.**

- *A push to main*: `.github/workflows/ci.yml` has the jobs `build`,
  `fast` and `conventional`, and `contents: read`. `build` builds the
  flake on each platform and holds the binary's line to
  `headwater revision $(git rev-parse HEAD), built by `; `conventional`
  checks the commits since the newest `v*` tag.
  `git grep -E 'release-commit|set-version|git tag|git push|gh release|0\.0\.0' -- .github/`
  prints nothing. `set-version.sh`, `release-commit.sh`,
  `check-versions.sh` and `check-release.sh` are gone, and no
  `versions` or `release` task stands in `moon.yml`, `nix/moon.yml`,
  `.moon/workspace.yml` or `treefmt.nix`.
- *The notes' template*: `cliff.toml`'s `[changelog]` names no
  `output`. `devenv shell -- release-preview` prints `## v0.5.0
  (2026-12-12)` and its notes, and `git status --porcelain` then prints
  nothing.

### scan-report

**One form, derived the same way every time.**

- *Derived twice*: `thirty_two_the_derivation_is_deterministic`
  (`crates/headwater-core/tests/report.rs`) passes.
- *The revision that derived it*:
  `thirty_two_a_report_names_the_revision_that_derived_it`
  (`crates/headwater/tests/scan.rs`) passes. `options()` gives
  `headwater` the binary's `HEADWATER_REVISION`, and the docs of
  `Options::headwater` and `Report::headwater` say it is the revision
  that derived the report (32).

### held-state

**One event for each scan.**

- *A run that finds one tier due*:
  `c6_a_run_that_scans_a_tier_writes_one_event` passes.
- *A run that finds no tier due*:
  `c6_a_run_that_scans_no_tier_writes_nothing` passes.
- *The revision that made the findings*:
  `thirty_one_a_scans_event_names_the_revision_that_made_it`
  (`crates/headwater-core/tests/held.rs`) passes.
  `schema/v1/Scanned.schema.json` describes `headwater` as "The revision
  of headwater that made the findings: the commit that its binary
  names." with the fixtures' revision as its example, and
  `crates/headwater-store/src/events/v1.rs` carries the same schema.
  `core`'s `held`, `report` and `store` tests and `plugin-boomdrive`'s
  `capture` tests pass with the fixtures' revision.

### command-line and release-version

The removed requirements, "The binary names its version and revision",
"Main's tree names no release" and "A release is cut from its release
commit", describe nothing that stands: the version line, the release
scripts, their tasks and CI's `version`, `binaries` and `release` jobs
are gone, and `versioning` holds what replaces them.

## The rest of the work

- `crates/headwater-lookups/src/seams.rs` sends the user agent
  `headwater (+https://github.com/boomdrivedev/headwater)`.
- `flake.nix`'s package is `name = "headwater"` with
  `env.HEADWATER_REVISION = revision`, and takes `pkgs.sqlite` and
  `pkgs.pkg-config`, so it builds.
- `CLAUDE.md`'s "Releases" section says what the change says, and
  `docs/adr/0010-headwater-names-no-version-and-releases-nothing-itself.md`
  is `number: 10`, `status: proposed`.
