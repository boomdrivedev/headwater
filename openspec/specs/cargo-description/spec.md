# cargo-description Specification

## Purpose
The Cargo dependency description (C.2): the normal, dev and build
dependencies of every package a tracked `Cargo.toml` declares, pinned at
the version `Cargo.lock` resolves, with the requirement read as Cargo
reads it.

## Requirements

### Requirement: The declarations of every package

The description SHALL read, in every `Cargo.toml` the checkout tracks
that declares a `[package]`, each entry of `[dependencies]`,
`[dev-dependencies]` and `[build-dependencies]`, and of the same tables
under each `[target.<platform>]`, located at
`<path>#/<table>/<key>` and labelled by its key (40, 53, C.2).

#### Scenario: A target's dev dependency

- **WHEN** `crates/core/Cargo.toml` names `serde` under `[dependencies]` and `libc` under `[target.'cfg(unix)'.dev-dependencies]`
- **THEN** both are declarations, `libc` located at `crates/core/Cargo.toml#/target/cfg(unix)/dev-dependencies/libc`

### Requirement: A Cargo identity

A registry dependency SHALL have the identity `pkg:cargo/<package>`, its
`package` key's name where it renames one. A `git` dependency on GitHub
SHALL have `pkg:github/<owner>/<repo>`, and one on another host SHALL be
unread, naming the host. A `path` dependency with no `git` or version is
the repository's own and no declaration (1, 2, C.1, C.2).

#### Scenario: A renamed dependency

- **WHEN** `Cargo.toml` names `json = { package = "serde_json", version = "1" }`
- **THEN** its identity is `pkg:cargo/serde_json`, labelled `json`

#### Scenario: A git dependency at a revision

- **WHEN** `Cargo.toml` names `weir-capture = { git = "https://github.com/boomdrivedev/weir", rev = "4b7bdae" }`
- **THEN** its identity is `pkg:github/boomdrivedev/weir` and its pin is unknown, naming the revision

#### Scenario: A path dependency

- **WHEN** `Cargo.toml` names `headwater-core = { path = "../headwater-core" }`
- **THEN** it is no declaration

### Requirement: A workspace's dependency is inherited

A dependency written `{ workspace = true }` SHALL take its requirement,
its `package` and its source from `[workspace.dependencies]` of the
nearest `Cargo.toml` above it that declares a `[workspace]`, and stay
located in the member that names it (2, 40).

#### Scenario: Inherited semver

- **WHEN** the root's `[workspace.dependencies]` names `semver = "1"` and `crates/core/Cargo.toml` names `semver = { workspace = true }`
- **THEN** the declaration at `crates/core/Cargo.toml#/dependencies/semver` has the identity `pkg:cargo/semver` and the range `1`

### Requirement: The pin is the version Cargo.lock resolves

The pin SHALL be the version the `Cargo.lock` beside the package's
workspace resolves for that package's dependency, as the lock's entry
for the package names it. The range SHALL be the requirement, read as
Cargo reads it, and the declaration SHALL carry the registry the lock
names as its source (3, 40, 56, C.2).

#### Scenario: Two versions of one crate in the lock

- **WHEN** `Cargo.lock` holds `syn 1.0.109` and `syn 2.0.87`, and the member's entry names `syn 2.0.87` among its dependencies
- **THEN** the member's declaration of `syn` is pinned at `2.0.87`

#### Scenario: One package depending on two versions of a crate

- **WHEN** a package's `Cargo.toml` names `rand = "0.8"` and `rand07 = { package = "rand", version = "0.7" }`, and its entry in `Cargo.lock` names `rand 0.7.3` and `rand 0.8.5`
- **THEN** `rand` is pinned at `0.8.5` and `rand07` at `0.7.3`, each at the version its requirement admits

#### Scenario: No lock

- **WHEN** a package's `Cargo.toml` names `serde = "1"` and no `Cargo.lock` stands beside its workspace
- **THEN** the pin of `serde` is unknown, saying no lock resolves it, and its range is `1`

### Requirement: A package's workspace is the one Cargo finds

A package's workspace, whose `Cargo.lock` pins it and whose
`[workspace.dependencies]` it inherits, SHALL be the root its
`package.workspace` names, else the nearest `[workspace]` at or above it
that does not exclude it, else the package alone (3, C.2).

#### Scenario: A package its workspace excludes

- **WHEN** the root's `[workspace]` names `exclude = ["fuzz"]`, and `fuzz/Cargo.toml` names `libfuzzer-sys = "0.4"` beside a `fuzz/Cargo.lock` resolving it to `0.4.7`
- **THEN** the pin of `libfuzzer-sys` is `0.4.7`

### Requirement: A lock that does not parse is unread

A `Cargo.lock` that does not parse SHALL make every declaration it would
pin unread, naming the lock and the reason (1, C.2).

#### Scenario: A broken Cargo.lock

- **WHEN** `Cargo.lock` is not TOML beside a workspace naming `serde`
- **THEN** `serde` is unread, naming `Cargo.lock`

### Requirement: The move Cargo spells

The move to a version SHALL be `cargo update -p <package>`: for a git
dependency, the package its entry names after workspace inheritance, or
its key where it names none (2, 66, C.2).

#### Scenario: Moving serde

- **WHEN** the move of `serde` to `1.0.215` is asked for
- **THEN** it is `cargo update -p serde`

#### Scenario: An inherited, renamed git dependency

- **WHEN** the root's `[workspace.dependencies]` names `wc = { package = "weir-capture", git = "https://github.com/boomdrivedev/weir", tag = "v0.3.0" }`, a member names `wc = { workspace = true }`, and the move of its dependency to `0.4.0` is asked for
- **THEN** it is `cargo update -p weir-capture`

### Requirement: A git dependency's revision is the commit Cargo.lock resolves

A `git` dependency's declaration SHALL carry the commit `Cargo.lock`
resolves for its package, the text after `#` in the lock entry's
`source`, so a branch can be asked about it; and none where the lock
resolves none (C.2; `pin`).

#### Scenario: weir at a revision

- **WHEN** `Cargo.toml` names `weir-capture = { git = "https://github.com/boomdrivedev/weir", rev = "4b7bdae" }`, and `Cargo.lock`'s entry for `weir-capture` has the source `git+https://github.com/boomdrivedev/weir?rev=4b7bdae#4b7bdae0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6`
- **THEN** its pin is unknown, naming the revision, and its declaration carries the revision `4b7bdae0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6`

#### Scenario: No lock entry

- **WHEN** `Cargo.toml` names a git dependency and `Cargo.lock` holds no entry for its package
- **THEN** its declaration carries no revision
