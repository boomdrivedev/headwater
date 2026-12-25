## ADDED Requirements

### Requirement: A release is offered once its files are there

A run SHALL offer no capture of a newer release while the report of any
repository that takes it names a missing file of it, to that repository or
to another, since a release lands once by its key. The completion SHALL
fail the package once for each such repository, naming the repository, the
version, the file and the reason, so that the source is run again
(`a-channels-move-runs-each-source-that-reads-it-within-a-minute`).

#### Scenario: The first run after the channel moved

- **WHEN** `acme/web-app`'s flake takes cli's file for `x86_64-linux` at `v1.2.3`, `stable` moved to 1.3.0 a minute ago, and the file at `v1.3.0` answers 404
- **THEN** the run offers no 1.3.0, and its completion fails `pkg:github/acme/cli` with the why `acme/web-app: 1.3.0 waits for https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz: HTTP 404`

#### Scenario: The run after the file came

- **WHEN** the next run finds that the file answers 200
- **THEN** it offers `release/github/acme/cli/1.3.0`, and fails nothing for cli

#### Scenario: Another repository that takes no file

- **WHEN** `acme/web-app` waits for a file of cli 1.3.0, and `acme/infra` pins cli's source alone at `v1.2.3` and takes it
- **THEN** the run offers no 1.3.0, and the run after the file came offers it to `["acme/web-app", "acme/infra"]`

#### Scenario: A repository that ignores the package

- **WHEN** `acme/web-app` waits for a file of cli 1.3.0 and its `[updates] ignore` names cli, and `acme/infra` takes cli and waits for none
- **THEN** the run offers 1.3.0 to `["acme/infra"]`

#### Scenario: A file that never came

- **WHEN** `stable` moved to 1.3.0 an hour ago, and the file for `x86_64-linux` is still not there
- **THEN** the run offers 1.3.0 as any other release

## MODIFIED Requirements

### Requirement: The move travels in the offer

Each capture SHALL carry, among its facts, the move to its release that
each declaration's ecosystem spells, a flake input's pinned at a tag
among them, and a flake or devenv input's on a branch moved to its
branch's head, and none where none is spelled. A flake's inputs at a tag SHALL have one
move together (66; section 9;
`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

#### Scenario: An npm release outside its range

- **WHEN** `react` is declared at `^18.2.0`, pinned at `18.3.1`, and `19.0.0` is newer
- **THEN** the capture of `19.0.0` carries the move `npm install react@19.0.0`

#### Scenario: A flake input

- **WHEN** a flake pins sluice at the ref `v0.97.2`, claimed at `flake.nix:42`, and 0.97.5 is newer, released at the tag `v0.97.5`
- **THEN** the capture of 0.97.5 carries the move `sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: The schema sets on their branch

- **WHEN** a `[[git]]` entry names schemas for `stable`, `devenv.yaml:15` names schemas at the revision `3713d3138a934704e357f70c646e2c693f96c8ba`, and `stable`'s head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` is newer
- **THEN** the capture of `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` is `pkg:github/boomdrivedev/schemas@1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and carries the move `sed -i.orig -E -e '15s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas`

#### Scenario: A tool's source and its files

- **WHEN** a flake takes cli's source at the ref `v1.2.3`, claimed at `flake.nix:4`, and its file for `x86_64-linux` at the tag `v1.2.3`, claimed at `flake.nix:7`, and 1.3.0 is newer, released at the tag `v1.3.0`
- **THEN** the capture of 1.3.0 carries the move `sed -i.orig -E -e '4s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '7s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`
