## MODIFIED Requirements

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
