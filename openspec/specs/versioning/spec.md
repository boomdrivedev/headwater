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
file, commit one, make a tag or make a GitHub release. git-cliff, in
timber's publish, names each version under `cliff.toml`, and timber tags
the commit that main landed. `cliff.toml` SHALL name no output for
git-cliff to write, so headwater takes no release commit.

#### Scenario: A push to main

- **WHEN** `.github/workflows/ci.yml` runs on a push to main
- **THEN** it builds the flake on each platform, runs the fast layer and checks the Conventional Commits since the newest `v*` tag, and makes no commit, no tag and no GitHub release

#### Scenario: The notes' template

- **WHEN** git-cliff reads `cliff.toml`
- **THEN** its `[changelog]` names no `output`, and `devenv shell -- release-preview` prints the next version and its notes and writes no file
