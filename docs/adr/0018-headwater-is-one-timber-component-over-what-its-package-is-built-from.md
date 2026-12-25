---
number: 18
title: headwater is one timber component over what its package is built from
status: proposed
date: 2026-12-13
decision-makers:
- the change headwater-declares-what-timber-releases's design
- its apply stage, which wrote it into `.config/timber.toml`, `check-release.sh` and `check-release-cases.sh`
- the chore headwaters-checks-build-its-program-for-each-system, which gave the component its three archives
---

# headwater is one timber component over what its package is built from

Status: proposed, until the user has seen it as a record. It is
proposed to Boom as the decision
`headwater-is-one-timber-component-over-what-its-package-is-built-from@67563b8b6c30`,
which waits for the user's accept. The choices below are the change's
design's own (D1 to D6), made on the rules written, so cheap to change.

## Context and problem statement

headwater makes no version of its own. No file of its tree carries one,
and timber's publish names, tags and records each version of a landing
on `main`
(`no-file-of-a-tree-carries-a-version@18dd08b92756`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`;
record 0010). timber reads what it releases from `.config/timber.toml`
at a landed revision
(`the-policy-is-read-from-a-landed-revision@eb34397cb996`), and
headwater's tree held no such file. So timber would take the whole tree
as one component, `repository`, under its given rule: a landing of the
site, the specs or the records alone would make a version, and a
breaking change would make headwater 1.0.0. Main's job that runs
`timber publish` and then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`)
needs the policy to name headwater first.

Every host of the family takes headwater through Boomdrive's flake,
which builds it from headwater's own flake at a release tag and copies
`plugins/boomdrive` of the same tagged tree as headwater's Boomdrive
plugin (`the-flakes-set-is-each-tool-at-a-release-tag`,
`plugins-come-from-the-tools-flake`). headwater's flake builds its one
package with `buildRustPackage`: `src = self`, Rust at the version
`.prototools` names, the lock `Cargo.lock`, and `cargo build -p
headwater`, which reads the workspace's manifest, its lock and each
member.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. One component, `headwater`, of the program's three archives

`.config/timber.toml` declares one `[[component]]` of the program, named
`headwater`, whose outputs are `headwater-x86_64-linux.tar.gz`,
`headwater-aarch64-linux.tar.gz` and `headwater-aarch64-darwin.tar.gz`,
each a `file`
(`every-family-tool-has-a-command-line-for-each-system-and-a-site`). Each
is built by its moon task, `cli:dist-<system>`, on its own system in
sluice's pool, whose signed verdict names it, so the publish takes the
file the checks built and builds none
(`each-file-is-built-once-and-taken-everywhere-by-its-digest`,
`a-publish-with-verdicts-asks-the-build-seam-for-nothing`). headwater's
GitHub release holds the three. A host takes headwater through
Boomdrive's flake, or a version's archive.

- Not taken: no output, so that a version is a name and a tag alone. A
  person without Nix could not take headwater, and each host would build
  it.
- Not taken: the Mac's archive on deneb, whose system is `macos-arm64`.
  The pool's Mac is the system `pool-macos-arm64`, so no archive is built
  on a computer of the family's.
- Not taken: no `[[component]]`. timber would take the whole tree as
  the one component `repository`, so a landing of the site or the specs
  alone would make a version.

### D2. The paths are what headwater's archives and package are built from

The paths are `.prototools`, `Cargo.lock`, `Cargo.toml`, `crates/**`,
`flake.lock`, `flake.nix`, `plugins/**` and `rust-toolchain.toml`: the
workspace's manifest, its lock and its members' folders, which each
`cargo build` reads; the flake and its lock, which are the package's
build itself; `.prototools`, which names the Rust of both builds and the
zig and cargo-zigbuild of the archives; and `rust-toolchain.toml`, which
gives rustup the archives' targets. `plugins/**` holds the plugin's crate,
which is also the plugin the set copies at the tag. The rule is derived
from the tree, not from a list kept beside it: each member that
`Cargo.toml`'s `[workspace]` names lies under a path, and so do the five
files and each file `flake.nix` names by a path relative to it; each
path is one of those files, or `<d>/**` for a top-level folder `<d>` that
holds a member.

- Not taken: `schema/**`, which sluice's paths name. The build reads the
  Rust that weir's generator writes from `schema/` into
  `crates/headwater-store/src/events/`, and `store:schema-generated`
  holds the two the same, so a change of the events changes `crates/**`.
- Not taken: `devenv.nix` and `devenv.lock`. Neither build reads them: the
  pool, which proto alone sets up, enters no devenv shell.
- Not taken: every path but the site's, as Boomdrive's flake declares.
  A landing of the specs, the records or the checks would make a version
  that changes nothing a host runs.

The inputs of the three `cli:dist-<system>` tasks are the same paths, all
of them. cargo reads neither `flake.nix` nor `flake.lock`, but a change of
one makes a version, and a version's archives are the ones its own merge
built, so each names the version's own tree. timber's tasks take its
flake's files the same way; weir has no flake.

- Not taken: the flake's two files left out of the tasks' inputs. A version
  that `flake.lock` alone made would carry archives that name the tree of
  an older version. The cost is a build of the three for each such landing.

### D3. The prefix is `v`

`prefix = "v"`, as each of headwater's tags from `v0.1.0` has been, and
as `cliff.toml`'s `tag_pattern` reads them, so timber's derivation finds
`v0.4.0` among the tags that carry the prefix.

- Not taken: a prefix of the component's name, `headwater-v`. No tag of
  headwater carries it, so timber would find no release of the
  component to count from.

### D4. The bump is the one `cliff.toml`'s `[bump]` gives

`[version]` gives `features_always_bump_minor = true` and
`breaking_always_bump_major = false`: a feature bumps the minor version,
and a breaking change bumps the minor version while the major version
is 0, as `cliff.toml`'s `[bump]` gave every version up to `v0.4.0`.
`cliff.toml` keeps its `[bump]`, so `release-preview` names the version
that timber's publish names. The policy gives no initial version: the
component has a release tag.

- Not taken: timber's given rule. A breaking change would make
  headwater 1.0.0, which no one has decided.
- Not taken: `[bump]` out of `cliff.toml`. `release-preview` would then
  reckon with git-cliff's given bump and name another version than
  timber's publish.

### D5. The history stands as it is

`main` reaches `v0.4.0` by the merge that kept its tree (record 0010),
so timber's first publish of headwater counts from it, at the version
that the commits since `v0.4.0` that touch the component's paths call
for. Each tag after it names a commit that `main` landed
(`a-versions-tag-names-the-commit-that-main-landed`).

- Not taken: a check that `HEAD` reaches `v0.4.0`, as flume's
  `root:release` holds its merge. `main`'s history only grows, so what
  holds now holds for good, and such a check would read tags that a
  checkout may lack, so its task could never replay.

### D6. `root:release` holds the policy, and `root:release-cases` holds the check

`check-release.sh [<root>]` is `root:release`, in `check-fast`. It reads
`.config/timber.toml`, `Cargo.toml` and `cliff.toml` as JSON by the nix
`devenv.nix` pins (`tools-at-their-pinned-versions`), with
`builtins.fromTOML`, offline and read-only against a dummy store, and
each `./<path>` that `flake.nix` names outside its comments. It fails
with one line `release: <file>: <what>` for each break of D1 to D4, and
reads only its inputs, so its task replays.
`check-release-cases.sh` is `root:release-cases`, in `check-fast`: each
case is a scratch copy of the four files with one break of the spec
`versioning`'s scenarios planted, and the tree's own files pass as the
first case (`wrong-input-is-one-table-of-cases-for-each-input`). Two
tasks, since each check is one task (`one-task-per-check`). Neither is
tagged `check-static`: the gate runs format, lint and type checks alone
(record 0004).

- Not taken: a test of a crate. The policy is a file of the tree that no
  crate reads, and a crate's test would read the root's files from
  outside its own folder.
- Not taken: a Nix check that reads the policy with `builtins.fromTOML`
  and holds its paths to a list written in the test, as Boomdrive's
  `nix/tests/publish.nix` does. A new member of the workspace would
  pass.

### Consequences

- Good: a landing makes a version of headwater only where it changes
  what a host takes, its package or its Boomdrive plugin, and a new
  member of the workspace or a new file the flake reads cannot fall
  outside the component.
- Good: `release-preview` and timber's publish name the same version.
- Bad: a landing that changes only a test or a dev-dependency of a
  member, or only the plugin's tests, makes a version, though the
  binary is the same; it is a prerelease unless its commits are a
  feature or a fix.
- Bad: the policy names no signer and no acceptance until main's job
  lands, and no gate runs `root:release`; timber refuses a policy it
  cannot read, naming the file, and the fast layer runs the check on
  each push to `main` in CI.
- Bad: the check reads the flake's files by `./<path>` alone; a new form,
  such as `self + "/x"`, is a change to the flake whose writer adds it
  to the check.
