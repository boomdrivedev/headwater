# Design

## Context

See proposal.md for why. Today:

- `Cargo.toml`'s `[workspace.package]` holds `version = "0.0.0"`, and
  each of the five crates takes it by `version.workspace = true`.
  `Cargo.lock` gives each of them `0.0.0`. No other manifest of the tree
  names headwater's version: `site/package.json` is private and names
  none, and `plugins/boomdrive` has no manifest beside its `Cargo.toml`.
- `crates/headwater/build.rs` gives the crate `HEADWATER_REVISION`, the
  value of the build's `HEADWATER_REVISION` where it is not empty, else
  the HEAD of the checkout, else `unknown`, and `HEADWATER_BUILD`,
  `<rustc -V> for <target>`. It runs again when HEAD or the branch that
  HEAD names moves. `src/main.rs` joins `CARGO_PKG_VERSION`, the
  revision and the build into clap's version:
  `headwater 0.0.0, revision <commit>, built by <rustc -V> for <target>`.
- `CARGO_PKG_VERSION` is read in two more places. `options()` in
  `src/main.rs` gives it as `Options::headwater`, which the report gives
  as its `headwater` and `held::findings` writes as the `Scanned`
  event's `headwater`. `HostHttp` in `crates/headwater-lookups/src/seams.rs`
  sends it in its user agent, `headwater/0.0.0`.
- CI (`.github/workflows/ci.yml`) has five jobs. `build` builds the
  flake on Linux and macOS and holds the package and the binary to
  `0.0.0`. `fast` runs the fast layer. `conventional` checks the
  Conventional Commits since the newest `v*` tag. `version`, `binaries`
  and `release` make a release commit off main with `release-commit.sh`
  and `set-version.sh`, build the binaries from it, tag it and publish
  it. `root:versions` (`check-versions.sh`) and `root:release`
  (`check-release.sh`) hold the scripts and the workflow's lines to that
  scheme.
- The tags `v0.1.0` to `v0.4.0` name release commits off main. The store
  landed after `v0.4.0`, so no release wrote a `Scanned` event.
  boomdrivedev/schemas holds no schema of headwater's.
- timber's publish derives a version under the rule that
  `.config/timber.toml`'s `[version]` gives, or its given rule where the
  repository keeps no such file: the prefix `v`, the initial version
  `0.1.0`, and both of git-cliff's bump settings true. It counts only the
  tags that the landed commit reaches. It renders a version's notes under
  the repository's `cliff.toml`
  (`a-versions-notes-are-rendered-by-the-version-rules-tool@69f971311f1b`).
  headwater keeps no `.config/timber.toml`.

## Goals / Non-Goals

**Goals:**

- No manifest of headwater's tree names a version
  (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`).
- `headwater --version` names the revision and the build, and no
  version
  (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`).
- No script or workflow of the tree writes a version, commits one, makes
  a tag or makes a GitHub release
  (`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
- headwater takes no release commit, and `cliff.toml` stays the template
  of its notes
  (`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).

**Non-Goals:**

- Declaring headwater to timber and the job of main's workflow that runs
  `timber publish` and `timber follow` (proposal.md, Impact).
- A version that a running headwater reads from the package that
  installed it.
- Any change of the build script's choice of revision, which already
  gives a value, else the checkout's HEAD, else `unknown`.

## Decisions

### 1. No manifest names a version, and Cargo's lock keeps its own `0.0.0`

`Cargo.toml`'s `[workspace.package]` keeps `edition` and `license` and
drops `version` and its comment. Each of the five crate manifests drops
`version.workspace = true`. Cargo reads a manifest with no version as
`0.0.0`, so `Cargo.lock` keeps `0.0.0` for each of headwater's crates and
does not change. Cargo writes that value, and nothing reads it as
headwater's version.

- Not taken: `Cargo.lock` left untracked, so that no tracked file holds
  `0.0.0`. The flake builds from the lock, and the lock pins weir's and
  LiveStore's revisions.

### 2. The version line is the family's

`headwater --version` and `headwater -V` print `headwater revision
<commit>, built by <rustc -V> for <target>`, the line of timber's and
millpond's binaries, which weir's and sluice's changes of the same name
give theirs
(`timbers-binary-names-its-revision-and-its-build@0961172594e9`).
`src/main.rs` gives clap `version = VERSION_LINE`, where `VERSION_LINE`
is `revision <HEADWATER_REVISION>, built by <HEADWATER_BUILD>`. The build
script gives both values today, so it changes only in its doc.

```console
$ headwater --version
headwater revision 9c1786a960ddfa50f30e8739c1130313336b0c18, built by rustc 1.99.1 (<commit> <date>) for aarch64-apple-darwin
```

- Not taken: `headwater 0.0.0, revision …`. It names a version that no
  build has.

### 3. The report and the `Scanned` event name the revision

`options()` gives `Options::headwater` the binary's `HEADWATER_REVISION`.
The report's `headwater` and the `Scanned` event's `headwater` therefore
give the commit that `headwater --version` names. Each field keeps its
name, since the report's form only gains fields (35). The docs of
`Options::headwater`, `Report::headwater` and `Findings::headwater` say
that it is the revision of headwater that derived the report or made the
findings, and the example in `held.rs`'s module doc gives a commit.

`schema/v1/Scanned.schema.json` says the same of `headwater`, and its
example gives a commit. weir's generator writes the Rust again into
`crates/headwater-store/src/events/v1.rs`. Version 1 changes in place:
no schema set holds headwater's schema and no release wrote a `Scanned`
event, so no reader holds the old words
(`a-released-schema-version-never-changes@8d7857bc2a2e`). An event that a
build from a place wrote before this change gives `0.0.0`, which is
still a string that the schema admits.

Clause 32 says that an answer depends on headwater's version. A build
carries no version, and its revision names its bytes, which is what
timber's index names with a version. So the revision is the one thing
that the clause needs, and the clause holds unchanged.

The test fixtures that give `headwater: "0.0.0"` give a revision, so no
file of the tree gives headwater a version.

- Not taken: the version from the package that installed the binary,
  as `a-tool-reads-its-version-from-the-package-that-installed-it@41afd6e985c5`
  proposes for the tools that greet a resident. headwater greets none,
  and the field must name the build that made the findings, which the
  revision names exactly.
- Not taken: a new field `revision` beside `headwater`. `headwater`
  would still give `0.0.0`, a version that no build has.
- Not taken: a version 2 of the schema. No reader holds version 1's
  words.

### 4. The user agent names headwater and its home

`HostHttp` sends `headwater (+https://github.com/boomdrivedev/headwater)`.
The index, deps.dev and OSV lookups use it.

- Not taken: `headwater/<revision>`. The lookups crate has no build
  script, and the revision would come into it by a parameter of each
  lookup that only the header reads.

### 5. headwater releases nothing itself

CI keeps `build`, `fast` and `conventional`, and loses `version`,
`binaries`, `release` and the `release` concurrency group. `build`
builds the flake and holds the binary's line to the commit that it
built: `headwater revision $(git rev-parse HEAD), built by …`. It no
longer reads the package's version, which there is none of.
`conventional` keeps its range from the newest `v*` tag by version. Its
comment says that the older tags name release commits off main.

`set-version.sh`, `release-commit.sh`, `check-versions.sh` and
`check-release.sh` are deleted, with the tasks `root:versions` and
`root:release`. No task takes their place. No gate task checks that a
manifest names no version or that a workflow makes no tag
(`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`).

- Not taken: a job that tags main's landed commit and publishes the
  binaries until timber's publish runs for headwater. timber names and
  tags each version
  (`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`),
  and a tag that CI made would name a version that timber's index does
  not hold.
- Not taken: `check-versions.sh` written again to fail on a manifest's
  version or a workflow's tag, as sluice's change of the same name does.
  It is a gate task that checks a pattern of the code.

### 6. The flake's package names no version

The package takes `name = "headwater"` in place of `pname` and
`version`, and the flake drops its read of `[workspace.package]`. It
keeps `env.HEADWATER_REVISION = self.rev or self.dirtyRev or "unknown"`.
nixpkgs' Rust builder takes `name` alone where `cargoLock` gives the
dependencies. The head comment says that the package names its revision
and that timber names the version.

- Not taken: `version = "0.0.0"` or `"unstable"`. Either is a version in
  a file.
- Not taken: sluice's `withVersion`, which writes a version beside the
  binary. headwater reads no version at run time, and the set that pins
  headwater's flake by a tag names the tag itself.

### 7. `cliff.toml` keeps its tables, and headwater takes no release commit

`cliff.toml` keeps its `[changelog]`, `[git]` and `[bump]` tables. Its
`[changelog]` names no `output`, so headwater takes no release commit
and keeps no changelog file. Its head comment says that timber's publish
renders each version's notes under it, that the version comes from
timber's version rule, and that `release-preview` reads `[git]` and
`[bump]`. `devenv.nix`'s comment on git-cliff and `release-preview`'s
description say what timber's publish would name from here.

timber's publish takes the bump from its own rule, not from `[bump]`.
`[bump]` keeps headwater's line for `release-preview`: a feature bumps
the minor, and a breaking change before 1.0 bumps the minor too.

- Not taken: `[bump]` and `tag_pattern` removed, as weir's change does.
  `release-preview` would then follow git-cliff's defaults, under which a
  breaking change makes `1.0.0`, unlike headwater's releases so far.
- Not taken: a changelog file. headwater keeps none, and each version
  would wait one more landing for its tag.

### 8. The record

`docs/adr/0010` records decisions 1 to 7 as proposed, with the paths not
taken. Main holds record 0009, which this branch does not, so the record
takes 0010.

## Risks / Trade-offs

- [No release until timber's publish runs for headwater] → The bolt's
  later change declares headwater to timber. Until then, the Boomdrive
  set keeps headwater at `v0.4.0`.
- [timber's publish counts only the tags that the landed commit reaches,
  and `v0.1.0` to `v0.4.0` name release commits off main] → Its given
  rule would name `v0.1.0` again. The later change's `[version]` gives
  an `initial` after `v0.4.0` and `breaking_always_bump_major = false`,
  so that headwater's line goes on from `v0.4.0` as `[bump]` has it.
- [`Cargo.lock` holds `0.0.0` for each crate] → It keeps the letter of
  `no-file-of-a-tree-carries-a-version` only as far as cargo's lock
  allows. Nothing reads the value.
- [A build with neither `.git` nor `HEADWATER_REVISION` names the
  revision `unknown`, and its report gives `unknown`] → The flake gives
  the revision, and a cargo build in a checkout reads HEAD.
- [A report's consumer that read `headwater` as a version reads a
  commit] → No consumer compares it as a version: the capture passes the
  report on, and the field's description says what it holds.

## Migration Plan

The change lands with the bolt. No store, configuration or command of a
host changes. A binary of an earlier release keeps its line.
