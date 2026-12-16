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

### Requirement: The pages build gets bun from bun's own action

The job `build` of `pages.yml` SHALL take bun 1.4.2, the version that
the devenv shell holds, by `oven-sh/setup-bun`, and build the site with
it. No job of `pages.yml` SHALL install Nix or devenv.

#### Scenario: A push to main that touches the site

- **WHEN** `pages.yml` runs
- **THEN** its job `build` installs bun 1.4.2 by `oven-sh/setup-bun`, runs `bun install --frozen-lockfile` and `bun run build` in `site`, and uploads `site/dist`, and no step of either job installs Nix or devenv

### Requirement: devenv.nix asserts the version of bun and of Biome

`devenv.nix` SHALL name the version of bun and of Biome that the devenv
shell takes, and SHALL assert each on nixpkgs' package
(`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: devenv.lock moves bun or Biome

- **WHEN** devenv.lock locks a nixpkgs whose bun or Biome is not the version that `devenv.nix` names
- **THEN** the devenv shell fails to evaluate, in the change that moves it

### Requirement: root:workflow-tools holds the workflows' bun and Biome to devenv.nix's pins

The task `root:workflow-tools` SHALL read each workflow under
`.github/workflows` and `devenv.nix`, and SHALL fail where a step of
`oven-sh/setup-bun` names a `bun-version`, or a step of
`biomejs/setup-biome` a `version`, other than the one `devenv.nix`
asserts, or none. It SHALL read files alone, and SHALL be tagged
`check-static`, so each branch's gate runs it.

#### Scenario: The tree as it lands

- **WHEN** `root:workflow-tools` runs over the tree
- **THEN** it passes: the bun steps of `ci.yml` and `pages.yml` name bun 1.4.2 and the Biome step of `ci.yml` names Biome 2.5.13, the versions that `devenv.nix` asserts

#### Scenario: A workflow's bun differs from the pin

- **WHEN** a step of `oven-sh/setup-bun` names a `bun-version` other than the one `devenv.nix` asserts, or names none
- **THEN** `root:workflow-tools` fails and names the workflow, the step's line, the version it names and the version `devenv.nix` asserts

#### Scenario: A workflow's Biome differs from the pin

- **WHEN** a step of `biomejs/setup-biome` names a `version` other than the one `devenv.nix` asserts, or names none
- **THEN** `root:workflow-tools` fails and names the workflow, the step's line, the version it names and the version `devenv.nix` asserts

#### Scenario: The pin moves

- **WHEN** `devenv.nix` asserts another bun or Biome and the workflows are left as they were
- **THEN** `root:workflow-tools` fails for each step of that tool

#### Scenario: devenv.nix asserts no version

- **WHEN** `devenv.nix` asserts no version of `pkgs.bun` or of `pkgs.biome`
- **THEN** `root:workflow-tools` fails and says which
