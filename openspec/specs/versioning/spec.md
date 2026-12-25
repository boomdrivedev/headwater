# versioning Specification

## Purpose
What headwater's tree, its binary and its flake say of headwater's
version: the tree carries none, the program names its tree and its build,
and prints the version that its installer wrote beside it, and timber's
publish, never the tree, names and tags each version.

## Requirements

### Requirement: No file of the tree carries headwater's version

No manifest of headwater's crates SHALL name a version, in
`[workspace.package]` or in a crate's `[package]`, and the flake's
package SHALL name none. `Cargo.lock` SHALL give each of headwater's
crates the `0.0.0` that cargo records for a manifest that names no
version, and nothing SHALL read that as headwater's version.

#### Scenario: Cargo reads the workspace

- **WHEN** `cargo metadata --format-version 1 --no-deps --locked` reads the workspace
- **THEN** it succeeds, each of headwater's six crates is at `0.0.0`, the version cargo gives a manifest that names none, and no manifest names a `version`

#### Scenario: The flake's package

- **WHEN** the flake's `packages.<system>.default` is evaluated
- **THEN** its name is `headwater` and it has no `version`

### Requirement: headwater names its installed version, its tree and its build

`headwater --version` and `headwater -V` SHALL print one line,
`headwater <version>, tree <id>, built by <compiler> for <target>`, and
exit 0. `<version>` SHALL be the one that `headwater.version` gives in the
folder of the executable, read as headwater runs and through every link;
where none is given the line SHALL be `headwater tree <id>, built by
<compiler> for <target>`
(`a-tool-reads-its-version-from-the-package-that-installed-it@aaa7de0c898b`).

#### Scenario: The version line

- **WHEN** `headwater --version` runs with no `headwater.version` beside it
- **THEN** it prints `headwater tree <id>, built by rustc <release> for <target>` and a newline, exits 0, and the line holds no `0.0.0`

#### Scenario: An installed headwater

- **WHEN** the file `headwater.version` beside the executable holds `0.7.0-bolt.a-bolt.2` and a newline, and headwater is run through a link in another folder
- **THEN** the line begins `headwater 0.7.0-bolt.a-bolt.2, tree <id>, built by `

#### Scenario: A file that gives no version

- **WHEN** `headwater.version` is empty, holds `v0.7.0`, holds a version with build metadata, or holds two lines
- **THEN** the line begins `headwater tree <id>, built by `

#### Scenario: The short flag

- **WHEN** `headwater -V` runs
- **THEN** it prints the line that `headwater --version` prints

### Requirement: A build is named by its checkout's tree

The tree id of a build SHALL be the one that `HEADWATER_TREE` gives it,
where that is not empty, else the id that git gives the tracked files of
its checkout as they are on disk, else `unknown`. The program SHALL hold no
version and no commit
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@96349d88f992`).

#### Scenario: Two commits of the same files

- **WHEN** one compiler builds headwater, in one folder, from two commits whose tracked files are the same
- **THEN** the two programs are the same, byte for byte

#### Scenario: A build of the flake

- **WHEN** the flake's package is built from a commit
- **THEN** its `bin/headwater --version` names the tree of that commit, and `nix:build`, which main's gate requires, fails where it does not

### Requirement: The headwater program alone holds its build's id

The package `headwater` SHALL hold the program alone: it takes its tree id
and its build from its build script, and hands them as values to
`headwater-command`, the library that holds the command line. No other
package of the workspace SHALL depend on `weir-git-tree`, so a commit
compiles no library again. A test of the library SHALL give it an id of the
test's own.

#### Scenario: A commit with no change of code

- **WHEN** a commit changes no file that a crate is built from, and the program is built again
- **THEN** cargo compiles the package `headwater` alone

#### Scenario: The library given an id

- **WHEN** the example `headwater` of `headwater-command`, whose tree id is `4b825dc642cb6eb9a060e54bf8d69288fbee4904` and whose build is `rustc 0.0.0 for a-test`, is run with `--version`
- **THEN** it prints `headwater tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test`

### Requirement: The tree makes no version, no tag and no release

No script or workflow of headwater's tree SHALL write a version into a
file, commit one, make a tag or make a GitHub release by a step of its
own. git-cliff, in timber's publish, names each version under
`cliff.toml`, and timber, which the workflow `timber` runs by timber's
action, tags the commit that main landed and makes each GitHub release
by its installation. `cliff.toml` SHALL name no output for git-cliff to
write, so headwater takes no release commit.

#### Scenario: The workflows and the scripts

- **WHEN** the tree's workflows, scripts and moon tasks are read
- **THEN** none runs git-cliff, `git tag`, a push of `refs/tags/` or `gh release` by a step or a command of its own

#### Scenario: The notes' template

- **WHEN** git-cliff reads `cliff.toml`
- **THEN** its `[changelog]` names no `output`, and `devenv shell -- release-preview` prints the next version and its notes and writes no file

### Requirement: timber's policy declares headwater and its site

`.config/timber.toml` SHALL declare two components, `headwater` and
`site`. `headwater` SHALL carry the prefix `v` and pack
`headwater-<system>.tar.gz` for `x86_64-linux`, `aarch64-linux` and
`aarch64-darwin`, each projected as a `file` and built by
`cli:dist-<system>`. `root:release` SHALL fail naming the file and each
break (`a-version-belongs-to-a-declared-component@599ce9146994`,
`every-family-tool-has-a-command-line-for-each-system-and-a-site@1c08e84c50cd`).

#### Scenario: The policy as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes

#### Scenario: A policy that is not headwater of its three archives and the site

- **WHEN** `root:release-cases` gives, each in a copy of the tree, no `.config/timber.toml`, a file that is not TOML, a third `[[component]]`, headwater the name `cli`, no component `site`, headwater's outputs without `headwater-aarch64-darwin.tar.gz`, headwater no `projections`, a `[build.outputs]` table of a fifth file, `headwater.tar.gz`, each of the three archives built by `cli:build`, and headwater `prefix = "headwater-v"`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

### Requirement: The site's component packs the archive that site:release builds

The component `site` SHALL pack the one output `headwater-site.tar.gz`,
projected as a `file`, carry the prefix `site-v`, and hold `site/**` and
`.prototools`, what `site:release` reads, among its paths.
`[build.outputs]` SHALL build `headwater-site.tar.gz` by `site:release`,
and nothing beside it and headwater's three archives. `root:release` SHALL fail naming the file and each break
(`a-site-is-a-component-that-timber-publishes-and-applies@49a3c060963d`).

#### Scenario: A site that is not its archive

- **WHEN** `root:release-cases` gives, each in a copy of the tree, the site `outputs = ["site.zip"]`, the site's archive projected as `npm`, the site `prefix = "v"`, the site's paths without `site/**`, and the site's archive built by `site:build`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

### Requirement: headwater's paths are what its archives and its package are built from

Each member of `Cargo.toml`'s `[workspace]`, `Cargo.toml`, `Cargo.lock`,
`rust-toolchain.toml`, `flake.nix`, `flake.lock` and each file that
`flake.nix` reads SHALL lie under a path of the component `headwater`.
Each path SHALL be one of those files, or `<d>/**` for a top-level folder
`<d>` that holds a member. `root:release` SHALL fail naming what no path
holds, and each path of another form
(`a-components-paths-hold-every-file-its-release-is-built-from@bffd7b8b4ee9`).

#### Scenario: The paths as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml`, `Cargo.toml` and `flake.nix`
- **THEN** each member, each of the five files and `.prototools`, which `flake.nix` reads, lies under a path of the component, and `root:release` passes

#### Scenario: Paths that leave out what the package is built from

- **WHEN** `root:release-cases` gives, each in a copy of the tree, the component's paths with `crates/**` left out, with `plugins/**` left out, with `.prototools` left out, with `flake.lock` left out, and with `rust-toolchain.toml` left out
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the member or the file that no path holds

#### Scenario: A build that reads more than the paths hold

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a `Cargo.toml` whose `[workspace]` names a member `tools/extra`, and a `flake.nix` that reads `./nix/extra.nix`
- **THEN** `root:release` fails over each copy, naming `tools/extra` or `nix/extra.nix`, which no path holds

#### Scenario: A path that holds what the package is not built from

- **WHEN** `root:release-cases` gives, each in a copy of the tree, the component's paths with `site/**` added, with `openspec/**` added, and with `**` added
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the path

### Requirement: timber's policy gives headwater's bump

`.config/timber.toml`'s `[version]` and `cliff.toml`'s `[bump]` SHALL
each give `features_always_bump_minor = true` and
`breaking_always_bump_major = false`, so `release-preview` names the
version that timber's publish names. `root:release` SHALL fail naming
the file, the table and each key that it does not give so
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@7ee3c91fc588`).

#### Scenario: The bump as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and `cliff.toml`
- **THEN** each gives both keys as this requirement says, so a feature bumps the minor version and a breaking change bumps the minor version while the major version is 0, and `root:release` passes

#### Scenario: Another bump

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[version]`, a policy with `breaking_always_bump_major = true`, a policy with `features_always_bump_minor = false`, and a `cliff.toml` with `breaking_always_bump_major = true`
- **THEN** `root:release` fails over each copy, naming the file, `[version]` or `[bump]`, and the key

### Requirement: The workflows are sluice's pool and timber's one workflow

`.github/workflows/` SHALL hold sluice's pool, `sluice.yml` and
`sluice-pr.yml`, and timber's one workflow, `timber.yml`, and no other
file. `root:release` SHALL fail naming a fourth workflow and each of the
three that is missing
(`every-merge-and-each-deploy-runs-one-timber-workflow@285f9e892b47`,
`sluice-runs-in-a-workflow-by-its-own-action@ac4acdec6758`).

#### Scenario: The workflows as they land

- **WHEN** `command ls .github/workflows` runs
- **THEN** it lists `sluice-pr.yml`, `sluice.yml` and `timber.yml`, and `root:release` passes

#### Scenario: A fourth workflow or a missing one

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a workflow `ci.yml` beside the three, and a tree with no `sluice-pr.yml`
- **THEN** `root:release` fails over each copy, naming the workflow

### Requirement: The workflow timber publishes and applies by timber's action alone

`.github/workflows/timber.yml` SHALL be what `timber init actions` writes
from the policy at main's landed head, with the one line
`registry: ${{ vars.TIMBER_REGISTRY }}` that timber-action's current
major requires. Its one job, `timber`, SHALL hold one step,
`boomdrivedev/timber-action`, and no step that runs a command.
`root:release` SHALL fail naming the file where it does not
(`timber-runs-in-a-ci-job-by-its-own-action@e013f4825b1b`).

#### Scenario: A push to main publishes and follows

- **WHEN** `.github/workflows/timber.yml` runs on a push to main, or on the cloud's dispatch
- **THEN** its one step runs `boomdrivedev/timber-action`, named by its major version, `@v1`, or, in a workflow that a stuck version stops, by the full hash of its fix build's commit (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@c09b2145aeec`), with the registry and `vars.TIMBER_DRIVE`, which publishes the pushed head where it changes a component, names and tags its version, follows each version that the publish named, and applies each installation the cloud dispatches, signing as `main`

#### Scenario: A step of the workflow's own

- **WHEN** `root:release-cases` gives a copy of the tree whose `timber.yml` holds a second step, `run: timber publish`
- **THEN** `root:release` fails over it, naming `.github/workflows/timber.yml` and its two steps

### Requirement: The workflow timber names timber-action by its major version or a fix build's commit

The one step of `.github/workflows/timber.yml` SHALL be
`boomdrivedev/timber-action` named by its major version, `@v1`, or, in a
workflow that a stuck version stops, by the full hash of its fix build's
commit
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@c09b2145aeec`).

#### Scenario: v1 is stuck

- **WHEN** timber-action's `v1` installs a timber whose fault stops the publish
- **THEN** the step names, by its full hash, the commit of timber-action whose release file names timber's fix build and the SHA-256 of each of its archives

### Requirement: timber's policy lists timber.yml as main and sluice.yml as forge

`[signers.main]` SHALL list the workflow `timber.yml` on main for
provenance and promotion, and `[signers.forge]` the workflow
`sluice.yml` on main for the verdicts of `site:release` and of each
`cli:dist-<system>`, each a workflow in the tree. The rule
lists each workflow with no ref; headwater's two listings still end in
`@refs/heads/main`. `root:release` SHALL fail naming
`.config/timber.toml` and each break
(`timber-signs-in-a-ci-job-by-its-workflow-identity@35cbbb36cbfa`).

#### Scenario: The signers as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and finds `.github/workflows/timber.yml` and `.github/workflows/sluice.yml`
- **THEN** `main` lists `https://github.com/boomdrivedev/headwater/.github/workflows/timber.yml@refs/heads/main`, `forge` lists `https://github.com/boomdrivedev/headwater/.github/workflows/sluice.yml@refs/heads/main`, and it passes

#### Scenario: A signer that is not its workflow

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[signers.main]`, one whose `main` lists `publish.yml`, one whose `main` lists `refs/heads/beta`, one whose `main` has `kinds = ["provenance"]`, one with no `[signers.forge]`, one whose `forge` lists `timber.yml`, one for each of the four tasks whose `forge`'s checks leave it out, and trees with no `timber.yml` and with no `sluice.yml`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

### Requirement: A version counts on main's provenance and forge's verdict of each archive

`[acceptance]` SHALL require `main`'s provenance and `forge`'s verdict of
`site:release` and of each `cli:dist-<system>`, so a publish takes each
file from its check's cache entry and builds none
(`a-publish-with-verdicts-asks-the-build-seam-for-nothing@6c7560548546`).
`root:release` SHALL fail naming `.config/timber.toml` and each break.

#### Scenario: An acceptance that does not require main's provenance and forge's verdict

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[acceptance]`, one whose `[acceptance]` requires a provenance by `laptop`, and one for each of the four tasks that requires no verdict of it
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and `[acceptance]`

### Requirement: headwater's GitHub release and the site's Worker follow beta

`[installations.headwater.github]`, a `github_release` whose assets are
headwater's three archives, and `[installations.site.live]`, a
`cloudflare_workers` deploy of `headwater-site.tar.gz` from `site/` to
the Worker `headwater-site` at `headwater.boomdrive.dev`, SHALL each
follow `beta`; stable SHALL move only by a person's promotion.
`root:release` SHALL fail naming the file and each break
(`boomdrives-own-sites-deploy-to-cloudflare-workers-through-timber@239a34727949`).

#### Scenario: A version that beta takes

- **WHEN** a landing changes headwater, the site or both, and beta takes each version it names
- **THEN** timber.yml's job makes headwater's GitHub release at the version's tag, with its notes as its text and the version's three archives as its assets, and deploys the site's archive to its Worker

#### Scenario: An installation that does not follow beta

- **WHEN** `root:release-cases` gives, each in a copy of the tree, the GitHub release following `stable`, no `[installations.headwater.github]`, a GitHub release with no asset, and the Worker deployed from `docs`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the installation

### Requirement: root:commits checks each commit with git-cliff

The task `root:commits` SHALL run the shell's git-cliff under
`cliff.toml`, whose `require_conventional` refuses a commit that is not a
Conventional Commit, over the commits since the newest tag
`v<major>.<minor>.<patch>`, or over every commit where there is none. The
task SHALL be tagged `check-static`, so each branch's gate runs it, and
SHALL never replay a cached run.

#### Scenario: The tree as it lands

- **WHEN** `root:commits` runs over the tree
- **THEN** git-cliff finds every commit since the newest release tag conventional, and the task passes

#### Scenario: A commit that is not conventional since the newest tag

- **WHEN** a commit since the newest release tag is not a Conventional Commit, and no parser skips it
- **THEN** `root:commits` fails

#### Scenario: A commit that is not conventional before the newest tag

- **WHEN** a commit that the newest release tag reaches is not a Conventional Commit
- **THEN** `root:commits` passes

#### Scenario: No release tag

- **WHEN** the history holds no tag `v<major>.<minor>.<patch>`
- **THEN** `root:commits` checks every commit

### Requirement: cliff.toml skips the commits that git and sluice write

`cliff.toml`'s parsers SHALL skip a merge commit, a commit that
`git revert` wrote, and the commit `sluice candidate`, in which sluice
joins a branch and its work, so `root:commits` refuses none of them.

#### Scenario: sluice's candidate

- **WHEN** the gate runs `root:commits` on a combination whose last commit is `sluice candidate`
- **THEN** `root:commits` passes where every other commit is conventional

#### Scenario: A revert

- **WHEN** a commit since the newest release tag is one that `git revert` wrote, `Revert "..."`
- **THEN** `root:commits` passes, and the version's notes leave the commit out
