# repository-reading Specification

## Purpose
One reading of a repository state, the checkout as it stands, from which
every answer of a scan is derived, made without changing anything in the
repository (5, 31).

## Requirements

### Requirement: A reading names its repository state

A reading SHALL name the checkout's path, the commit git names for it, and
whether the checkout holds changes its commit does not, read from tracked
files as they stand, committed or not (31).

#### Scenario: A checkout with an uncommitted change

- **WHEN** a checkout whose `flake.lock` was changed after its commit is read
- **THEN** the reading names the commit, marks the state as holding changes, and reads the pins the changed lock gives

### Requirement: Reading changes nothing

Reading a repository state SHALL change nothing in it: files SHALL be read
as plain files, and git SHALL be asked only with `--no-optional-locks`, so
it refreshes no index (5).

#### Scenario: The checkout's bytes before and after

- **WHEN** a checkout is read
- **THEN** every file of the checkout, and git's index, refs and configuration, hold the same bytes as before

### Requirement: The bound dependency descriptions

A reading SHALL be read by every dependency description the binding names,
or, where `.config/headwater.toml` leaves them out, by every description
that recognises a file the checkout tracks, and SHALL name the
descriptions it was read by (51, 67). The descriptions are those of C.2,
and devenv's: `nix-flake`, `devenv`, `npm`, `python`, `cargo`, `go`,
`mise`, `github-actions`, `container-images` and `watch-list`.

#### Scenario: A flake with no binding

- **WHEN** a checkout holding `flake.lock` and no `.config/headwater.toml` is read
- **THEN** the reading names `nix-flake` as its one description

#### Scenario: A flake and a package.json

- **WHEN** a checkout tracking `flake.lock`, `package.json` and `Cargo.toml`, and no `.config/headwater.toml`, is read
- **THEN** the reading names `nix-flake`, `npm` and `cargo`, and holds the dependencies of all three

#### Scenario: A binding that names one description

- **WHEN** the same checkout's `[binding] dependency_descriptions` names `npm` alone
- **THEN** the reading names `npm` alone and holds no dependency of the flake or of Cargo

#### Scenario: A bound description that finds no file

- **WHEN** a checkout tracking `package.json` and no `.config/headwater-watch.toml` binds `[binding] dependency_descriptions = ["npm", "watch-list"]`
- **THEN** the reading names `npm` and `watch-list`, and holds the dependencies of `package.json` alone

#### Scenario: A checkout with no flake

- **WHEN** a checkout tracking no `flake.lock` and no other file any description recognises is read
- **THEN** the reading names no description and holds no dependency

#### Scenario: A devenv lock with no binding

- **WHEN** a checkout tracking `devenv.yaml`, `devenv.lock` and `Cargo.toml`, and no `.config/headwater.toml`, is read
- **THEN** the reading names `devenv` and `cargo`, and holds the dependencies of both

### Requirement: A tiers declaration that does not read is unread

Where `.config/headwater.toml` is refused, the reading SHALL name it as an
unread declaration at that path with the reason, and SHALL read the
repository as if it held no such file: the default tier alone, every
recognising description bound (1, C.7).

#### Scenario: A file that does not parse

- **WHEN** a checkout's `.config/headwater.toml` does not parse
- **THEN** the reading holds one unread declaration located at `.config/headwater.toml`, and its configuration is the default

### Requirement: A description reads the files the checkout tracks

Each description SHALL find its files among those git tracks in the
checkout, asked with `--no-optional-locks`, and read each as it stands,
committed or not. A file git does not track, an ignored one among them,
SHALL be read by no description (5, 31).

#### Scenario: An untracked manifest

- **WHEN** a checkout tracks `package.json` and holds an untracked `tools/package.json` and an ignored `node_modules/left-pad/package.json`
- **THEN** the npm description reads `package.json` alone

#### Scenario: A tracked manifest changed and not committed

- **WHEN** a tracked `go.mod` was changed after the commit to require `github.com/spf13/cobra v1.8.1`
- **THEN** the reading holds cobra at `1.8.1` and marks the state as holding changes
