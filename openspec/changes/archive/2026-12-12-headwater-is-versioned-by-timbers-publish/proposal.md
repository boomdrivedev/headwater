# Proposal

## Why

No file of a repository's tree carries a version. git-cliff, in timber's
publish, names the version of each landing that changes a component from
its Conventional Commits, and timber tags the commit that main landed
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`,
`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`). A binary
names its revision and its build, never a version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
A release commit, where a repository takes one, holds only git-cliff's
outputs
(`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).

headwater's tree breaks each of these rules. `Cargo.toml`'s
`[workspace.package]` gives `0.0.0` to each crate, and `headwater
--version` prints `headwater 0.0.0, revision …`. On each push to main,
CI's `version`, `binaries` and `release` jobs make a release commit off
main in which `set-version.sh` writes the version, build the binaries
again from that commit, tag it and publish it. The report and the
`Scanned` event give `CARGO_PKG_VERSION` as headwater's version, which is
`0.0.0` for every build once no manifest names a version.

## What Changes

- **No file of the tree carries a version.** `Cargo.toml`'s
  `[workspace.package]` names no `version`, and none of the five crates
  takes `version.workspace = true`. Cargo reads each crate as `0.0.0`,
  so `Cargo.lock` does not change.
- **BREAKING** `headwater --version` and `headwater -V` print
  `headwater revision <commit>, built by <rustc -V> for <target>`, the
  line that timber's and millpond's binaries print and that weir's and
  sluice's changes of the same name give theirs, and no version.
- **The report and the `Scanned` event name the revision.** The field
  `headwater` of the JSON report and of each `Scanned` event gives the
  commit that the binary names, in place of `0.0.0`. The field keeps its
  name, and `schema/v1/Scanned.schema.json` says what it holds.
- **The lookups' user agent names no version.** It is `headwater
  (+https://github.com/boomdrivedev/headwater)`.
- **BREAKING** headwater releases nothing itself. CI's `version`,
  `binaries` and `release` jobs go, with `set-version.sh`,
  `release-commit.sh`, `check-versions.sh`, `check-release.sh` and the
  tasks `root:versions` and `root:release`. CI's `build` job holds the
  binary's line to the commit that it built.
- **The flake's package names no version.** It is `name = "headwater"`,
  with the flake's revision given to its build as before.
- **`cliff.toml` stays**, the template under which git-cliff, in
  timber's publish, names each version and renders its notes. It names
  no output, so headwater takes no release commit. Its tables do not
  change.

## Capabilities

### New Capabilities

- `versioning`: what headwater's tree, its binary and its flake say of
  headwater's version. The tree carries none, the binary names its
  revision and its build, the flake's package names no version, and no
  script or workflow of the tree makes a version, a tag or a release.

### Modified Capabilities

- `release-version`: retired. Each of its requirements describes the
  release that headwater's own CI made. `versioning` replaces them.
- `command-line`: the requirement that the binary names its version
  and revision moves to `versioning`, as the binary naming its revision
  and its build.
- `scan-report`: a report names the revision of headwater that derived
  it, not a version.
- `held-state`: a `Scanned` event names the revision of headwater that
  made its findings.

## Impact

- Manifests: `Cargo.toml` and the `Cargo.toml` of `crates/headwater-core`,
  `crates/headwater-lookups`, `crates/headwater-store`,
  `crates/headwater` and `plugins/boomdrive`.
- Code: `crates/headwater` (the version line and the options in
  `src/main.rs`, the doc of `build.rs`, the binary's tests in
  `tests/scan.rs`); `crates/headwater-core` (the docs of the report's and
  the findings' `headwater`, and the fixtures that give it);
  `crates/headwater-lookups` (the user agent in `src/seams.rs`);
  `plugins/boomdrive` (the fixtures of its capture's tests).
- The store's schema: the description and the example of `headwater` in
  `schema/v1/Scanned.schema.json`, and the Rust that weir's generator
  writes from it into `crates/headwater-store/src/events/`. No schema
  set holds headwater's schema, and no release wrote a `Scanned` event.
- Release machinery: `.github/workflows/ci.yml`, `flake.nix`,
  `cliff.toml`, `devenv.nix`, the root's `moon.yml`, four root scripts
  removed, and the comments of `nix/moon.yml`, `.moon/workspace.yml` and
  `treefmt.nix` that name them.
- Words: `CLAUDE.md`'s releases section and its table of layers, and a
  record, `docs/adr/0010`, of the choices that the rules leave to this
  change.
- Out of scope: declaring headwater to timber in `.config/timber.toml`,
  with its component, its per-system binaries as outputs and its GitHub
  release installation, and main's job that runs `timber publish` and
  then `timber follow`
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`). No
  repository's workflow runs `timber publish` yet. That work is a later
  change on `bolt/headwater-is-released-by-timbers-publish`, which the
  planner orders. Until it lands, no landing of headwater takes a
  version, and the newest release stays `v0.4.0`.
