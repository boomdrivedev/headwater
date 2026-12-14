# Design

## Context

See proposal.md for why. Since `headwater-is-versioned-by-timbers-publish`
(record 0010), no file of headwater's tree carries a version, the binary
names its revision and its build, and nothing of headwater's makes a
version, a tag or a release. `cliff.toml` holds the template of the notes
and the bump that `release-preview` reckons with: `[bump]` gives
`features_always_bump_minor = true`, `breaking_always_bump_major = false`
and `initial_tag = "v0.1.0"`.

timber reads `.config/timber.toml` at a landed revision of the branch
that it governs (`the-policy-is-read-from-a-landed-revision@eb34397cb996`).
The file declares each component by its outputs, its paths and its tag
prefix, each output's build task and projection, and the version rule
(`a-version-belongs-to-a-declared-component@599ce9146994`). A version is
derived for one component, over the commits since its last release tag
that touch its paths, against the tags that carry its prefix and that
the landed revision reaches. timber matches each pattern of the paths
with `*` matching `/` too.

The family's other tools declare themselves the same way. sluice and
timber pack archives as `file` packages, each built by a moon task whose
verdict a pool on its own system signs. crew and flume pack no output: a
host takes each through a flake at the version's tag, so a version is a
name and a tag. Boomdrive's flake packs `install.sh` and `versions.json`.

Every host of the family takes headwater through Boomdrive's flake. The
set builds headwater from headwater's own flake at a release tag,
`github:boomdrivedev/headwater/v0.4.0` today, and copies
`plugins/boomdrive` of the same tagged tree whole as headwater's
Boomdrive plugin
(`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`,
`plugins-come-from-the-tools-flake@78305fd0bae0`). headwater's flake
builds its one package with `buildRustPackage`: `src = self`, Rust at the
version `.prototools` names, the lock `Cargo.lock`, and `cargo build -p
headwater`. Cargo reads the workspace's manifest, its lock and each
member: `crates/headwater-core`, `crates/headwater-lookups`,
`crates/headwater-store`, `crates/headwater` and `plugins/boomdrive`,
which the binary links. `crates/headwater/build.rs` reads git's `HEAD`,
which lies outside the tree. The flake's build is CI's: no moon task
builds headwater's package, so headwater has no `nix:build` whose inputs
a check could read.

headwater's tags run from `v0.1.0` to `v0.4.0`. Each names a release
commit off `main`. `main` reaches `v0.4.0` by the merge
`75cffdf chore(root): merge v0.4.0, so timber's first publish counts
from it`, which kept the tree. So the newest tag that `main` reaches is
the newest tag of all.

This design's decisions are proposed to Boom as
`headwater-is-one-timber-component-over-what-its-package-is-built-from@67563b8b6c30`,
which waits for the person's accept.

## Goals / Non-Goals

**Goals:**

- timber's publish names, tags and records each version of headwater
  from a policy that the tree declares, and from nothing a publisher
  supplies.
- A landing makes a version only where it changes what a host takes of
  headwater: its package or its Boomdrive plugin.
- A check holds the policy to what the package is built from, so a new
  member of the workspace or a new file the flake reads cannot fall
  outside the component.

**Non-Goals:**

- `[signers.main]` and `[acceptance]`. The signer is the workflow
  identity of the job that runs `timber publish` and `timber follow`
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`,
  `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`). The
  change that writes that job names its identity.
- An installation, such as a GitHub release that follows a channel, and
  any channel's policy.
- Archives of headwater for a host outside Nix.
- A change to the flake, to `cliff.toml` or to the history.

## Decisions

### 1. One component, `headwater`, that packs no output

`.config/timber.toml` declares one `[[component]]`, named `headwater`,
with `outputs = []`, and no `projections` and no `[build.outputs]`. A
version of headwater is a name and a tag, as a version of crew or flume
is. Each host takes the tagged tree through Boomdrive's flake.

- Not taken: archives of the binary, one for each system, packed as
  `file` as sluice and timber pack theirs. Each archive needs a moon task
  that builds it on its own system, and a verdict of that task signed by
  a pool on that system, so that a publish builds nothing
  (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`). headwater
  has no such task and no pool, and no host of the family installs an
  archive. A later policy can add outputs, and the versions keep their
  names.
- Not taken: no `[[component]]`. timber would take the whole tree as the
  one component `repository`, so a landing of the site or the specs
  alone would make a version.

### 2. The paths are what headwater's package is built from

```toml
paths = [
  ".prototools",
  "Cargo.lock",
  "Cargo.toml",
  "crates/**",
  "flake.lock",
  "flake.nix",
  "plugins/**",
]
```

The Cargo workspace is what the flake's `cargo build` reads: its
manifest, its lock and each member's folder. `crates/**` holds the four
crates, and `plugins/**` the plugin's crate, which is also the plugin
the set copies at the tag. The flake and its lock are the build itself,
and `.prototools` is the one file the flake reads besides `Cargo.lock`:
the Rust it builds with. So each landing that changes what a version of
headwater is made from, or what a host takes at its tag, moves the
version, and no other landing makes one.

The rule is derived from the tree, not from a list kept beside it: each
member that `Cargo.toml`'s `[workspace]` names lies under a path, and so
do `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock` and each file
that `flake.nix` names by a path relative to it (`./.prototools`,
`./Cargo.lock`). Each path is one of those files, or `<d>/**` for a
top-level folder `<d>` that holds a member. So a new member under
`crates/` is held as it lands, a member in a new folder or a new file of
the flake's fails the check until the paths name it, and a path such as
`site/**` or `**`, which holds what the package is not built from,
fails too.

- Not taken: `schema/**`, which sluice's paths name. The build reads the
  Rust that weir's generator writes from `schema/` into
  `crates/headwater-store/src/events/`, and `store:schema-generated`
  holds the two the same; only tests read `schema/` itself. A change of
  the events changes `crates/**`.
- Not taken: `devenv.nix`, `devenv.lock` and `rust-toolchain.toml`. The
  flake's build reads none of them: it takes Rust from `.prototools`,
  and `check-toolchain.sh` holds `rust-toolchain.toml` to it, so a move
  of the toolchain touches `.prototools`.
- Not taken: every path but the site's, as Boomdrive's flake declares.
  A landing of the specs, the records or the checks would make a version
  that changes nothing a host runs.
- Not taken: the inputs of a moon task, as flume's paths are
  `nix:build`'s. headwater has no task that builds its package, and the
  inputs of `cli:typecheck` name `schema/**` and the devenv files, which
  the package is not built from.

### 3. The prefix is `v`

`prefix = "v"`, as each of headwater's tags from `v0.1.0` has been, and
as `cliff.toml`'s `tag_pattern`, `^v[0-9]+\.[0-9]+\.[0-9]+$`, reads
them. timber's derivation then finds `v0.4.0` among the tags that carry
the prefix.

### 4. The bump is the one `cliff.toml`'s `[bump]` gives

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

A feature bumps the minor version, and a breaking change bumps the minor
version while the major version is 0, as `cliff.toml`'s `[bump]` gave
every version up to `v0.4.0`. `cliff.toml` keeps its `[bump]`, so
`release-preview` names the version that timber's publish names, and
the check holds both files to the same two keys. The policy gives no
initial version: the component has a release tag.

- Not taken: timber's given rule. A breaking change would make headwater
  1.0.0, which no one has decided.
- Not taken: `[bump]` out of `cliff.toml`. `release-preview` would then
  reckon with git-cliff's given bump and name another version than
  timber's publish.

### 5. The history stands as it is

`main` reaches `v0.4.0`, so timber's first publish of headwater counts
from it, at the version that the commits since `v0.4.0` that touch the
component's paths call for. Each tag after it names a commit that `main`
landed (`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).

- Not taken: a check that `HEAD` reaches `v0.4.0`, as flume's
  `root:release` holds its merge. `main`'s history only grows, so what
  holds now holds for good, and such a check would read tags that a
  checkout may lack, so its task could never replay.

### 6. `root:release` holds the policy, and `root:release-cases` holds the check

`check-release.sh [<root>]`, the repository by default, is
`root:release`, in `check-fast`. It fails with one line
`release: <file>: <what>` for each break of the spec `versioning`'s
three new requirements, and passes with one line that says what holds:

- It reads `<root>/.config/timber.toml`, `<root>/Cargo.toml` and
  `<root>/cliff.toml` as JSON by the nix that `devenv.nix` pins
  (`tools-at-their-pinned-versions@274efe1244ff`), with
  `builtins.fromTOML`, offline and read-only against a dummy store,
  with a scratch folder for nix's configuration and caches. A file that
  is missing or cannot be read as TOML is a finding. jq, devenv's, reads
  the JSON.
- It reads each `./<path>` that `<root>/flake.nix` names outside its
  comments, as the files the flake reads.
- An input that is a member folder `<m>` is held by a path `<d>/**` with
  `<m>` equal to `<d>` or under `<d>/`. An input that is a file `<f>` is
  held by the path `<f>`, or by a path `<d>/**` with `<f>` under `<d>/`.

It reads only its inputs, so its task replays: `/.config/timber.toml`,
`/Cargo.toml`, `/cliff.toml`, `/flake.nix`, `/check-release.sh`,
`/devenv.nix` and `/devenv.lock`.

`check-release-cases.sh` is `root:release-cases`, in `check-fast`, as
sluice's `root:release-cases` is for its `root:release`. Each case is a
scratch folder that holds a copy of the tree's `.config/timber.toml`,
`Cargo.toml`, `cliff.toml` and `flake.nix`, with one break of the spec's
scenarios planted. It runs `check-release.sh` over the folder and fails
naming the case where the script passes, or where its words do not name
the file and the break. The tree's own files pass as the first case
(`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`).

Two tasks, since each check is one task
(`one-task-per-check@1c550fb50c1d`): `root:release` holds the policy, and
`root:release-cases` holds `root:release`. sluice and timber name their
check of the same file `root:release`. Neither task is tagged
`check-static`: the gate runs format, lint and type checks alone, as the
user ruled (record 0004).

- Not taken: a test of a crate. The policy is a file of the tree that no
  crate reads, and a crate's test would read the root's files from
  outside its own folder.
- Not taken: a case of a Nix check that reads the policy with
  `builtins.fromTOML` and holds its paths to a list written in the test,
  as Boomdrive's `nix/tests/publish.nix` does. A new member of the
  workspace would pass.

### 7. The pages and the record

`CLAUDE.md`'s "Releases" section says that `.config/timber.toml`
declares headwater as one component that packs no output, over what its
package is built from, with the prefix `v` and `cliff.toml`'s bump, and
that main's job will add its signer. Its table of the layers, and the
comment of `.moon/workspace.yml` that lists the layers, name
`root:release` and `root:release-cases` among the root's fast tasks.
`docs/adr/0018-headwater-is-one-timber-component-over-what-its-package-is-built-from.md`
keeps decisions 1 to 6, proposed until the user's yes. No site page
says how headwater itself is released, so no page of the site changes.

## Risks / Trade-offs

- [A landing that changes only a test or a dev-dependency of a member
  makes a version, though the binary is the same] → The rule stays one:
  what the package is built from, and every member is linked into the
  binary. A version of such a landing is a prerelease unless its commits
  are a feature or a fix.
- [A landing of the plugin's tests alone, under `plugins/**`, makes a
  version] → The set copies the plugin's folder whole, so its tests are
  part of what a host takes. Its version is a prerelease unless its
  commits are a feature or a fix.
- [The policy names no signer until main's job lands] → Nothing runs
  `timber publish` for headwater before that job. The job's change adds
  `[signers.main]` and `[acceptance]`, with the requirements that hold
  them.
- [No gate runs `root:release`] → timber reads the policy at the landed
  revision and refuses one it cannot read, naming the file. The fast
  layer runs `root:release` on each push to `main` in CI, and by hand in
  each place.
- [`flake.nix` names a file in a form the check does not read, such as
  `self + "/x"`] → The check reads `./<path>`, the form the flake uses
  today. A new form is a change to the flake, whose writer adds it to
  the check.

## Migration Plan

The policy binds only once it lands on `main`, and timber reads it from
there. The next landing on `main` after main's job exists is the first
that timber publishes, counting from `v0.4.0`. To roll back, a change
removes `.config/timber.toml`, and timber again takes the tree as one
component under its given rule.
