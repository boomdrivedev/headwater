# versioning Specification

## Purpose
What headwater's tree, its binary and its flake say of headwater's
version: the tree carries none, the binary names its revision and its
build, and timber's publish, never the tree, names and tags each version.

## Requirements

### Requirement: No file of the tree carries headwater's version

No manifest of headwater's crates SHALL name a version, in
`[workspace.package]` or in a crate's `[package]`, and the flake's
package SHALL name none. `Cargo.lock` SHALL give each of headwater's
crates the `0.0.0` that cargo records for a manifest that names no
version, and nothing SHALL read that as headwater's version.

#### Scenario: Cargo reads the workspace

- **WHEN** `cargo metadata --format-version 1 --no-deps --locked` reads the workspace
- **THEN** it succeeds, each of headwater's five crates is at `0.0.0`, the version cargo gives a manifest that names none, and no manifest names a `version`

#### Scenario: The flake's package

- **WHEN** the flake's `packages.<system>.default` is evaluated
- **THEN** its name is `headwater` and it has no `version`

### Requirement: The binary names its revision and its build

`headwater --version` and `headwater -V` SHALL print one line,
`headwater revision <revision>, built by <compiler> for <target>`, exit
0 and name no version. `<revision>` SHALL be the commit that
`HEADWATER_REVISION` names where the build is given a value that is not
empty, else the commit that the HEAD of the build's checkout names, else
`unknown`. `<compiler>` SHALL be what the build's `rustc -V` prints, and
`<target>` the build's target.

#### Scenario: The version line

- **WHEN** `headwater --version` runs
- **THEN** it prints `headwater revision <revision>, built by rustc <release> for <target>` and a newline, exits 0, `<revision>` is 40 hexadecimal digits or `unknown`, and the line holds no `0.0.0`

#### Scenario: The short flag

- **WHEN** `headwater -V` runs
- **THEN** it prints the line that `headwater --version` prints

#### Scenario: A build of the flake

- **WHEN** the flake's package is built from a commit
- **THEN** its `bin/headwater --version` names that commit as its revision

### Requirement: The tree makes no version, no tag and no release

No script or workflow of headwater's tree SHALL write a version into a
file, commit one, make a tag or make a GitHub release by a step of its
own. git-cliff, in timber's publish, names each version under
`cliff.toml`, and timber, which the workflow `publish` runs by timber's
action, tags the commit that main landed. `cliff.toml` SHALL name no
output for git-cliff to write, so headwater takes no release commit.

#### Scenario: A push to main

- **WHEN** `.github/workflows/ci.yml` runs on a push to main
- **THEN** it builds the flake on each platform, runs the fast checks of the crates, the plugin and the site on each platform, and makes no commit, no tag and no GitHub release

#### Scenario: The notes' template

- **WHEN** git-cliff reads `cliff.toml`
- **THEN** its `[changelog]` names no `output`, and `devenv shell -- release-preview` prints the next version and its notes and writes no file

### Requirement: timber's policy declares headwater as one component

`.config/timber.toml` SHALL declare one component, `headwater`, with no
output, no projection and no build output, and the prefix `v`.
`root:release` SHALL fail naming the file and each break
(`a-version-belongs-to-a-declared-component@599ce9146994`,
`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`).

#### Scenario: The policy as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml`
- **THEN** it passes

#### Scenario: A policy that is not one component of no output

- **WHEN** `root:release-cases` gives, each in a copy of the tree, no `.config/timber.toml`, a file that is not TOML, a second `[[component]]`, the component the name `cli`, `outputs = ["headwater.tar.gz"]`, a `projections` table, a `[build.outputs]` table, and `prefix = "headwater-v"`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

### Requirement: The component's paths are what headwater's package is built from

Each member of `Cargo.toml`'s `[workspace]`, `Cargo.toml`, `Cargo.lock`,
`flake.nix`, `flake.lock` and each file that `flake.nix` reads by a path
relative to it SHALL lie under a path of the component. Each path SHALL
be one of those files, or `<d>/**` for a top-level folder `<d>` that
holds a member. `root:release` SHALL fail naming each of them that no
path holds, and each path of another form
(`plugins-come-from-the-tools-flake@78305fd0bae0`).

#### Scenario: The paths as they land

- **WHEN** `root:release` reads the tree's `.config/timber.toml`, `Cargo.toml` and `flake.nix`
- **THEN** each member, each of the four files and `.prototools`, which `flake.nix` reads, lies under a path of the component, and `root:release` passes

#### Scenario: Paths that leave out what the package is built from

- **WHEN** `root:release-cases` gives, each in a copy of the tree, the component's paths with `crates/**` left out, with `plugins/**` left out, with `.prototools` left out, and with `flake.lock` left out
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
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).

#### Scenario: The bump as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and `cliff.toml`
- **THEN** each gives both keys as this requirement says, so a feature bumps the minor version and a breaking change bumps the minor version while the major version is 0, and `root:release` passes

#### Scenario: Another bump

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[version]`, a policy with `breaking_always_bump_major = true`, a policy with `features_always_bump_minor = false`, and a `cliff.toml` with `breaking_always_bump_major = true`
- **THEN** `root:release` fails over each copy, naming the file, `[version]` or `[bump]`, and the key

### Requirement: The workflow publish publishes each landing by timber's action

`.github/workflows/publish.yml` SHALL run, on each push to `main`, one
job whose one step is `boomdrivedev/timber-action@v1`, given the
registry and the drive by the variables `TIMBER_REGISTRY` and
`TIMBER_DRIVE`, and granted `contents: write`, `id-token: write` and
`packages: write`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).

#### Scenario: A push to main publishes and follows

- **WHEN** `.github/workflows/publish.yml` runs on a push to main
- **THEN** its one job runs `boomdrivedev/timber-action@v1` with the registry and the drive, which publishes the pushed head and follows each version that the publish named, signing as `main`

### Requirement: The publish job holds no step of timber's beside the action

The job `publish` SHALL hold no step but the action's: none installs
timber, writes timber's settings, or runs `timber publish` or
`timber follow`. It SHALL run in the concurrency group `timber-publish`,
cancelling none in progress
(`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`).

#### Scenario: The job as it lands

- **WHEN** `.github/workflows/publish.yml` is read
- **THEN** its job `publish` has one step, `uses: boomdrivedev/timber-action@v1`, and the concurrency group `timber-publish` with `cancel-in-progress: false`

### Requirement: timber's policy names main's workflow as its signer

`.config/timber.toml`'s `[signers.main]` SHALL list
`https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/main`
with `kinds = ["provenance", "promotion"]`, the workflow it lists SHALL
be in the tree, and `[acceptance]` SHALL require a provenance that
`main` signed. `root:release` SHALL fail naming the file and each break
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and finds `.github/workflows/publish.yml`
- **THEN** it passes

#### Scenario: A signer that is not main's workflow

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[signers.main]`, one whose `main` lists `ci.yml`, one whose `main` lists `refs/heads/beta`, one whose `main` has `kinds = ["provenance"]`, and a tree with no `.github/workflows/publish.yml`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

#### Scenario: An acceptance that does not require main's provenance

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[acceptance]`, and one whose `[acceptance]` requires a provenance by `laptop`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and `[acceptance]`

### Requirement: The commit hook and the shell take one asserted convco

`devenv.nix` SHALL name the version of convco, SHALL assert it on
nixpkgs' package, and SHALL give that package to the commit-msg hook and
to the shell's `PATH` (`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: The shell's convco

- **WHEN** the devenv shell is entered
- **THEN** `convco --version` prints 0.6.3, and the commit-msg hook runs the same convco

### Requirement: root:commits checks each commit with the commit hook's convco

The task `root:commits` SHALL run the shell's convco with the hook's
flags, `--config .versionrc` and no other, over the commits since the
newest tag `v<major>.<minor>.<patch>` by version, or over every commit
where there is none, merge commits left out. It SHALL be tagged
`check-static`, so each branch's gate runs it, and SHALL never replay a
cached run.

#### Scenario: The tree as it lands

- **WHEN** `root:commits` runs over the tree
- **THEN** convco 0.6.3 finds every commit since the newest release tag conventional by `.versionrc`, and the task passes

#### Scenario: A commit that is not conventional since the newest tag

- **WHEN** a commit since the newest release tag is not a Conventional Commit by `.versionrc`
- **THEN** `root:commits` fails and names the commit

#### Scenario: A commit that is not conventional before the newest tag

- **WHEN** a commit that the newest release tag reaches is not a Conventional Commit
- **THEN** `root:commits` passes

#### Scenario: No release tag

- **WHEN** the history holds no tag `v<major>.<minor>.<patch>`
- **THEN** `root:commits` checks every commit

#### Scenario: The hook and the task agree

- **WHEN** the commit-msg hook refuses a message
- **THEN** `root:commits` fails a commit with that message, since both run the same convco with `--config .versionrc`
