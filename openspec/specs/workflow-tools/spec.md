# workflow-tools Specification

## Purpose
The tools that each job of headwater's GitHub workflows gets, and where
it gets them: Nix only in the job that builds the flake's package, and
each other tool from its own action or its own release.

## Requirements

### Requirement: Only the build of the flake's package installs Nix

Of the jobs of headwater's workflows under `.github/workflows`, only
the job `build` of `ci.yml`, which builds the flake's package, SHALL
install Nix. No other job SHALL install Nix, Cachix or devenv, enter a
shell that Nix builds, or run `nix`
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`).

#### Scenario: The workflows as they land

- **WHEN** each workflow under `.github/workflows` is read
- **THEN** the job `build` of `ci.yml` is the only job with a step that installs Nix, and no step of another job installs Nix, Cachix or devenv, or runs `nix`, `nix-shell` or `devenv`

#### Scenario: The build of the flake's package

- **WHEN** the job `build` of `ci.yml` runs on Linux and on macOS
- **THEN** it installs Nix, builds the flake's package `.#default`, and fails where `headwater --version` does not name the commit that it built

### Requirement: The job fast runs the fast checks of the crates, the plugin and the site

The job `fast` of `ci.yml` SHALL run each `check-fast` task of the
projects `core`, `lookups`, `store`, `cli`, `plugin-boomdrive` and
`site`, on Linux and on macOS. It SHALL run no task of the projects
`nix` and `root`, whose checks need Nix or a tool that only the devenv
shell gives.

#### Scenario: A pull request

- **WHEN** `ci.yml` runs on a pull request
- **THEN** the job `fast` runs on `ubuntu-latest` and on `macos-latest`, and on each it runs each `check-fast` task of `core`, `lookups`, `store`, `cli`, `plugin-boomdrive` and `site`, and no task of `nix` or `root`

#### Scenario: A failing test

- **WHEN** a test of a crate fails on Linux or on macOS
- **THEN** the job `fast` fails on that platform

### Requirement: The job fast gets each tool without Nix

The job `fast` SHALL get each tool from that tool's own setup: Rust by
rustup from `rust-toolchain.toml`, proto by proto's setup at the version
that `.moon/toolchains.yml` names, moon and Rust by proto at the
versions that `.prototools` pins, bun by bun's own action, and Biome by
Biome's own action. bun and Biome SHALL be the versions that the devenv
shell holds.

#### Scenario: The job's steps

- **WHEN** the job `fast` of `ci.yml` is read
- **THEN** its steps install the toolchain of `rust-toolchain.toml` by `rustup toolchain install`, proto and the pins of `.prototools` by `moonrepo/setup-toolchain` with `auto-install`, bun 1.4.2 by `oven-sh/setup-bun` and Biome 2.5.13 by `biomejs/setup-biome`, and no step installs Nix, Cachix or devenv

#### Scenario: The versions that the tasks run

- **WHEN** the job `fast` runs a task
- **THEN** proto is 0.63.1, moon is 2.6.1, Rust is 1.99.1, bun is 1.4.2 and Biome is 2.5.13

### Requirement: The job conventional runs convco's own release

The job `conventional` of `ci.yml` SHALL run convco 0.7.2 from convco's
release for x86_64 Linux. It SHALL first check the archive against the
SHA-256 digest that the workflow names, and SHALL fail before convco
runs where the digest differs. convco SHALL check the commits since the
newest `v*` tag by `.versionrc`.

#### Scenario: The commits of a pull request

- **WHEN** the job `conventional` runs
- **THEN** it downloads `convco-v0.7.2-x86_64-unknown-linux-musl.tar.gz` from convco's release `v0.7.2`, finds the digest `a34797bb6867d3444cce9466c96d49abea4cecd02cac12dce218b637570fd0d4`, and runs `convco check` over the commits since the newest `v*` tag

#### Scenario: An archive with another digest

- **WHEN** the archive that the job downloads does not have the digest that the workflow names
- **THEN** the job fails, and convco does not run

#### Scenario: A commit that is not conventional

- **WHEN** a commit since the newest `v*` tag is not a Conventional Commit by `.versionrc`
- **THEN** the job `conventional` fails and names the commit

### Requirement: The pages build gets bun from bun's own action

The job `build` of `pages.yml` SHALL take bun 1.4.2, the version that
the devenv shell holds, by `oven-sh/setup-bun`, and build the site with
it. No job of `pages.yml` SHALL install Nix or devenv.

#### Scenario: A push to main that touches the site

- **WHEN** `pages.yml` runs
- **THEN** its job `build` installs bun 1.4.2 by `oven-sh/setup-bun`, runs `bun install --frozen-lockfile` and `bun run build` in `site`, and uploads `site/dist`, and no step of either job installs Nix or devenv
