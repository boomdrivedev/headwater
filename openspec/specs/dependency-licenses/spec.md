# dependency-licenses Specification

## Purpose
The gate's read of the license of each crate that headwater's build
takes, so that no dependency binds headwater's own license, MIT OR
Apache-2.0.

## Requirements

### Requirement: The gate fails a crate whose license would bind headwater's

`root:licenses` SHALL read, with cargo-deny and the lock `Cargo.lock` holds, the license of each crate that the build of the workspace's crates resolves, for every target and every feature, dev-dependencies among them. It SHALL fail where a crate has no license, or only licenses that `deny.toml` does not allow it. It SHALL be tagged `check-static`, so each branch's gate runs it.

#### Scenario: Each crate's license is on the list

- **WHEN** `root:licenses` runs cargo-deny with `deny.toml` over the workspace
- **THEN** every crate has a license on the list, or an OR of licenses with one on it, or a license `deny.toml` allows for that crate by name, and the task passes

#### Scenario: A crate with a license off the list

- **WHEN** a crate that the workspace's build resolves has no license, or only a license that `deny.toml` does not allow it, such as GPL-3.0
- **THEN** cargo-deny names the crate and `root:licenses` fails

### Requirement: The license check fails a lock that it cannot read

`root:licenses` SHALL fail where `Cargo.lock` is missing, cannot be read or does not match the workspace's manifests, and SHALL write no lock in its place (`a-tools-dependencies-leave-its-license-free`).

#### Scenario: A lock that cannot be read

- **WHEN** `root:licenses` runs where `Cargo.lock` is missing, is not TOML, or does not match a crate's manifest
- **THEN** cargo-deny says what is wrong with the lock, `root:licenses` fails, and `Cargo.lock` is as it was

### Requirement: The license check reads the one ecosystem of headwater's program

`root:licenses` SHALL read crates alone, and headwater's program SHALL hold packages of no other ecosystem (`a-tools-dependencies-leave-its-license-free`).

#### Scenario: A crate that bundles npm packages

- **WHEN** the workspace's manifests are read for `weir-schema`, whose emitter bundles npm packages
- **THEN** only a crate's dev-dependencies name it, so the program holds none of those packages

#### Scenario: The site's packages

- **WHEN** `root:licenses` runs
- **THEN** it reads no npm package of `site/`, none of which the program holds

### Requirement: deny.toml allows only licenses that leave headwater free

`deny.toml` SHALL list only permissive licenses, which leave headwater free to be MIT OR Apache-2.0. It SHALL allow a license with a copyleft on its own files alone, such as MPL-2.0, only for a crate it names, with the record that holds the choice. It SHALL name each crate whose license it clarifies and the file it reads the license from.

#### Scenario: The list

- **WHEN** `deny.toml` is read
- **THEN** each license its list allows is permissive, none of GPL, LGPL, AGPL, MPL or another copyleft license is among them, each exception names its crate and its license, and each clarification names its crate and its license file

#### Scenario: A second crate under MPL-2.0

- **WHEN** a crate other than `version-ranges` that the workspace's build resolves is under MPL-2.0 alone
- **THEN** cargo-deny names the crate and `root:licenses` fails, until a change names it in `deny.toml`
