# command-archives Specification

## Purpose
The archives of the `headwater` program that each version carries, one for
each system it runs on: what each holds, how it is built, and what it
needs of the machine that runs it.

## Requirements

### Requirement: An archive of headwater for each system

`sh crates/headwater/dist.sh <system>` SHALL build the package
`headwater` with `--release --locked` for the system's target, static
musl for `x86_64-linux` and `aarch64-linux` and `aarch64-apple-darwin`
for `aarch64-darwin`, and pack the one binary `headwater` into
`crates/headwater/dist/headwater-<system>.tar.gz`
(`every-family-tool-has-a-command-line-for-each-system-and-a-site@1c08e84c50cd`).
It SHALL refuse any other system with its usage and exit 2.

#### Scenario: Each system's archive

- **WHEN** `cli:dist-cases` runs `dist.sh` over the cases `an-x86_64-linux-archive`, `an-aarch64-linux-archive` and `an-aarch64-darwin-archive`, each on a host that `uname` names as that system
- **THEN** each answer holds one cargo command, `cargo zigbuild --release --locked -p headwater --target <target>`, and an archive that holds `headwater` alone, and exits 0

#### Scenario: A system it does not build

- **WHEN** `cli:dist-cases` runs `dist.sh x86_64-darwin`
- **THEN** its answer is the usage, with no cargo command and no archive, and exits 2

### Requirement: An archive is built on its own system alone

`dist.sh` SHALL build the archive for a system only on a host of that system, as `uname -s` and `uname -m` name it. On a host of another system it SHALL fail, naming both systems, before it runs any cargo, and pack nothing.

#### Scenario: A host of another system

- **WHEN** `cli:dist-cases` runs `dist.sh x86_64-linux` on a host that `uname` names `Darwin arm64`, and `dist.sh aarch64-darwin` on one it names `Linux x86_64`
- **THEN** each answer names both systems, holds no cargo command and no archive, and exits 1

### Requirement: The archives build with the zig and cargo-zigbuild that .prototools lists

`dist.sh` SHALL build each archive with `cargo zigbuild`, given the zig that `zig env` names. Before it builds, it SHALL fail, running no cargo and packing nothing, unless `.prototools` lists zig and cargo-zigbuild, and the zig and the cargo-zigbuild that `cargo zigbuild` would run, the one in cargo's home before the one on `PATH`, are the listed releases (`the-linux-archives-build-with-zig-from-the-trees-pins@321fa2f62e9e`).

#### Scenario: A tool other than the one listed

- **WHEN** `cli:dist-cases` runs `dist.sh` over a zig of another release than the one listed, over a cargo-zigbuild in cargo's home of another release, and over a `.prototools` that lists no zig
- **THEN** each answer names what is wrong, holds no cargo command and no archive, and exits 1

### Requirement: Each archive's binary names its tree and needs no library but its system's

`dist.sh` SHALL fail, packing nothing, where the `headwater` it built answers `--version` with a line that does not begin `headwater tree ` and a tree id of 40 hexadecimal digits, where a Linux binary asks for a program interpreter or names a library to load, or where a macOS binary links a library outside `/usr/lib` and `/System` (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@96349d88f992`).

#### Scenario: A Linux binary that is not static

- **WHEN** `cli:dist-cases` runs `dist.sh x86_64-linux` over a `headwater` whose `readelf` shows an `INTERP` header, and over one with none that needs `libsqlite3.so.0`
- **THEN** each answer says that `headwater` for `x86_64-linux` is linked dynamically, holds no archive, and exits 1

#### Scenario: A macOS binary that links outside the system

- **WHEN** `cli:dist-cases` runs `dist.sh aarch64-darwin` over a `headwater` whose `otool` shows a library under `/nix/store` and one under `/opt/homebrew`
- **THEN** its answer names the two libraries, holds no archive, and exits 1

#### Scenario: A binary that names no tree

- **WHEN** `cli:dist-cases` runs `dist.sh x86_64-linux` over a `headwater` that answers `headwater 0.1.0`, and over one that answers `headwater tree unknown`
- **THEN** each answer names that line, holds no archive, and exits 1

### Requirement: A moon task builds each archive from the component's paths

`cli:dist-x86_64-linux`, `cli:dist-aarch64-linux` and `cli:dist-aarch64-darwin` SHALL each run `dist.sh` for its system, declare `crates/headwater/dist/headwater-<system>.tar.gz` as its one output, and take as inputs the paths of the component `headwater` in `.config/timber.toml` and nothing else, `flake.nix` and `flake.lock` among them, so each landing that makes a version builds the archives from its own files (`a-components-paths-hold-every-file-its-release-is-built-from@bffd7b8b4ee9`).

#### Scenario: A landing that changes flake.lock alone

- **WHEN** the gates require the three tasks, off since 28 December 2026, and a landing changes `flake.lock` and no other file, which makes a version
- **THEN** the pool builds the three archives again, and each program names the tree of that landing

#### Scenario: A landing of the site alone

- **WHEN** a landing changes only files under `site/`
- **THEN** no version of headwater is made, and the three tasks replay from their cache
