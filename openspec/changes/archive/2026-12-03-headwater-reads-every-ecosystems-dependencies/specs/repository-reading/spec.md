## MODIFIED Requirements

### Requirement: The bound dependency descriptions

A reading SHALL be read by every dependency description the binding names,
or, where `.config/headwater.toml` leaves them out, by every description
that recognises a file the checkout tracks, and SHALL name the
descriptions it was read by (51, 67). The descriptions are those of C.2:
`nix-flake`, `npm`, `python`, `cargo`, `go`, `mise`, `github-actions`,
`container-images` and `watch-list`.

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

## ADDED Requirements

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
