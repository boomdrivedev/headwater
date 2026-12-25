---
number: 10
title: headwater names no version and releases nothing itself
status: proposed
date: 2026-12-12
decision-makers:
- the change headwater-is-versioned-by-timbers-publish's design
- its apply stage, which wrote it into the manifests, the binary, the report, the store's schema, the lookups' user agent, CI, the flake, `cliff.toml` and `devenv.nix`, and gave the flake's package nixpkgs' SQLite
- the plan of the bolt headwater-is-released-by-timbers-publish, whose chore headwater-main-reaches-its-newest-release-tag made the merge of D8
---

# headwater names no version and releases nothing itself

Status: proposed, until the user has seen it as a record. That no file
of the tree carries a version, that a binary names its tree and its
build, and that timber names and tags each version are the family's
rules, cited below. How headwater's tree, its binary, its report, its
store, its CI and its flake follow them is the change's design's own,
made on the rules written, so cheap to change. D8 is the bolt's plan's,
and once main lands its merge, the merge stays in main's history.

## Context and problem statement

No file of a repository's tree carries a version
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`). git-cliff, in
timber's publish, names the version of each landing that changes a
component from its Conventional Commits
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`),
and timber tags the commit that main landed
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`). A
binary names its tree and its build, never a version or a commit
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@5c6e63569279`),
and prints the version that its installer wrote beside it
(`a-tool-reads-its-version-from-the-package-that-installed-it@b5f5efd2b1db`).
A release commit, where a repository takes one, holds only git-cliff's
outputs
(`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs@f9ee780abce3`).

headwater's tree broke each of these rules. `Cargo.toml`'s
`[workspace.package]` gave `0.0.0` to each crate, `headwater --version`
printed `headwater 0.0.0, revision …`, and on each push to main CI made
a release commit off main that wrote the version, built the binaries
from it, tagged it and published it. The report and the `Scanned` event
gave `CARGO_PKG_VERSION`, `0.0.0` for every build once no manifest
names a version.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. No manifest names a version, and Cargo's lock keeps its own `0.0.0`

`[workspace.package]` keeps `edition` and `license`, and none of the
six crates takes `version.workspace = true`. Cargo reads a manifest
with no version as `0.0.0`, so `Cargo.lock` keeps `0.0.0` for each of
headwater's crates and does not change. Cargo writes that value, and
nothing reads it as headwater's version.

- Not taken: `Cargo.lock` left untracked, so that no tracked file holds
  `0.0.0`. The flake builds from the lock, and the lock pins weir's and
  LiveStore's revisions.

### D2. The version line is the family's

`headwater --version` and `headwater -V` print `headwater <version>, tree
<id>, built by <rustc -V> for <target>`, and with no version written beside
the program, `headwater tree <id>, built by <rustc -V> for <target>`, the
line of weir's program. The crate `weir-git-tree` gives the tree and the
build, by one call in the build script. The program is a package of its
own, `crates/headwater`, and hands both to the library
`crates/headwater-command`, so a commit compiles no library again.

- Not taken: `headwater 0.0.0, tree …`. It names a version that no build
  has.
- Not taken: the id of the files that headwater is built from alone, by
  which a landing of a document would leave the program as it was. The
  family's rule names the root tree, and weir's crate gives no other id.

### D3. The report and the `Scanned` event name the tree

The report's `headwater` and the `Scanned` event's `headwater` give the
tree id that `headwater --version` names. Each field keeps its name,
since the report's form only gains fields (35).
`schema/v1/Scanned.schema.json` says so of `headwater`, and version 1
changes in place: no schema set holds headwater's schema and no release
wrote a `Scanned` event, so no reader holds the old words
(`a-released-schema-version-never-changes@8d7857bc2a2e`). Clause 32
says that an answer depends on headwater's version; the tree names
the build's files, which is what timber's index names with a version,
so the clause holds unchanged.

- Not taken: the version from the package that installed the binary
  (`a-tool-reads-its-version-from-the-package-that-installed-it@b5f5efd2b1db`).
  headwater greets no resident, and the field must name the build that
  made the findings, which the tree names also where no installer wrote a
  version.
- Not taken: a new field `tree` beside `headwater`. `headwater`
  would still give `0.0.0`, a version that no build has.
- Not taken: a version 2 of the schema. No reader holds version 1's
  words.

### D4. The user agent names headwater and its home

The index, deps.dev and OSV lookups send `headwater
(+https://github.com/boomdrivedev/headwater)`.

- Not taken: `headwater/<tree>`. The lookups crate has no build
  script, and the tree would come into it by a parameter of each
  lookup that only the header reads.

### D5. headwater releases nothing itself

CI keeps `build`, `fast` and `conventional`. `build` holds the binary's
line to what it built. `conventional` keeps its range from
the newest `v*` tag by version: the older tags name release commits off
main whose parents are main's, so the range still holds what main took
since. `set-version.sh`, `release-commit.sh`, `check-versions.sh` and
`check-release.sh` go, with the tasks `root:versions` and
`root:release`, and no task takes their place
(`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`).

- Not taken: a job that tags main's landed commit and publishes the
  binaries until timber's publish runs for headwater. A tag that CI made
  would name a version that timber's index does not hold.
- Not taken: `check-versions.sh` written again to fail on a manifest's
  version or a workflow's tag. It is a gate task that checks a pattern
  of the code.

### D6. The flake's package names no version

The package is `name = "headwater"`, with no `pname` and no `version`,
and the flake no longer reads `[workspace.package]`. It gives the build
`HEADWATER_TREE`, the tree id of its whole source, by weir's
`source-tree.sh`, since a Nix build has no checkout to ask. headwater reads
its version as it runs, from `headwater.version` beside the executable,
which its installer writes.

The package also takes nixpkgs' SQLite, `pkgs.sqlite` with
`pkgs.pkg-config`, on every platform. LiveStore's crates make bindgen
build SQLite's bindings at each build, and without SQLite's header the
package had built on no platform since the store landed, so no build
named itself.

- Not taken: `version = "0.0.0"` or `"unstable"`. Either is a version
  in a file.
- Not taken: sluice's `withVersion`, which writes a version beside the
  binary. Boomdrive's flake installs headwater and writes the file there.
- Not taken: libsqlite3-sys's `bundled` feature in place of nixpkgs'
  SQLite. Every cargo build, the devenv shell's too, would compile
  SQLite for the flake's sake alone.

### D7. `cliff.toml` keeps its tables, and headwater takes no release commit

`cliff.toml` keeps `[changelog]`, `[git]` and `[bump]`. `[changelog]`
names no `output`, so headwater takes no release commit and keeps no
changelog file. timber's publish renders each version's notes under it
and takes the version from its own rule; `[bump]` keeps headwater's line
for `devenv shell -- release-preview`, which shows what timber's publish
would name from here.

- Not taken: `[bump]` and `tag_pattern` removed. `release-preview`
  would then follow git-cliff's defaults, under which a breaking change
  makes `1.0.0`, unlike headwater's releases so far.
- Not taken: a changelog file. headwater keeps none, and each version
  would wait one more landing for its tag.

### D8. main reaches `v0.4.0` through a merge that keeps its tree

The tags `v0.1.0` to `v0.4.0` name release commits off main, and
timber's publish counts only the tags that the landed commit reaches.
The bolt lands one merge of `v0.4.0` made with git's `ours` strategy,
which keeps main's tree as it was and makes `v0.4.0` an ancestor of
each commit that main lands after it, so timber's first publish of
headwater counts from `v0.4.0`. No tag is moved or made again. The
older tags stay unreached, since git-cliff counts from the newest tag
that a commit reaches.

- Not taken: the declaration's `[version]` given an `initial` after
  `v0.4.0`. timber's rule would go on from a version that no tag main
  reaches names, and `release-preview`, which reads `cliff.toml`, would
  name `v0.1.0` again.
- Not taken: `v0.4.0` moved to a commit of main, or made again there.
  Whoever pins `v0.4.0` holds the release commit's bytes, and a moved
  tag gives other bytes the same name.

### Consequences

- Good: a binary, a report and an event each name the tree of the build
  that made them, and nothing in the tree says a version that no build
  has.
- Good: the flake's package builds again on Linux and macOS, as CI's
  `build` job holds it.
- Bad: no landing of headwater takes a version until headwater is
  declared to timber, and the newest release stays `v0.4.0`.
- Bad: main's history holds a merge whose tree is main's own, and the
  release commit `v0.4.0` names is one of its parents (D8).
- Bad: timber's given rule makes `1.0.0` of a breaking change, and
  breaking changes have landed since `v0.4.0`, so the declaration's
  `[version]` must give `breaking_always_bump_major = false`, as
  `[bump]` does, for headwater's line to go on from `v0.4.0`.
- A report's consumer that read `headwater` as a version, or as a commit,
  reads a tree id. `git log --all --format='%H %T'` lists the commits that
  hold it.
