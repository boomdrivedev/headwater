## ADDED Requirements

### Requirement: An archive input of devenv.lock is read as a flake's is

The description SHALL read an archive input of `devenv.lock` as the flake
description reads one of `flake.lock`, under the same binding: its
identity, its pin and its tag scheme by its address, and its claims the
lines of `devenv.yaml` that hold the address from `/<owner>/<repo>/` on. It
SHALL carry no revision
(`a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names`).

#### Scenario: A file of a GitHub release

- **WHEN** the lock's root names the input `cli-x86_64-linux`, whose node records `flake: false` and is of type `tarball` at `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz`, and `devenv.yaml` gives that address on line 9
- **THEN** it is a declaration of `pkg:github/acme/cli` at `devenv.lock#/nodes/cli-x86_64-linux`, pinned at `1.2.3`, with no revision and the one claim `devenv.yaml:9`

### Requirement: An archive input of devenv.lock moves alone

The move of an archive input of `devenv.lock` SHALL be the flake
description's edits, made in `devenv.yaml`, and then
`devenv update <input>`. Each input SHALL have a move of its own, since
`devenv update` takes one input (66).

#### Scenario: A file to 1.3.0

- **WHEN** `cli-x86_64-linux` is at the tag `v1.2.3`, claimed at `devenv.yaml:9`, and its move to `1.3.0` is asked for with the tag `v1.3.0` attested
- **THEN** the move is `sed -i.orig -E -e '9s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' devenv.yaml && rm devenv.yaml.orig && devenv update cli-x86_64-linux`

## MODIFIED Requirements

### Requirement: An input on GitHub has a Package URL identity

An input whose original reference the lock records as of type `github`
SHALL have the identity `pkg:github/<owner>/<repo>`, both lowercased. An
input of any other type that is no archive input, or naming no owner and
repository, SHALL be reported unread, naming its type or what it lacks (1, 2).

#### Scenario: The schema sets on GitHub

- **WHEN** the input `schemas` records the original `{"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "3713d3138a934704e357f70c646e2c693f96c8ba"}`
- **THEN** its identity is `pkg:github/boomdrivedev/schemas`

#### Scenario: A tarball input

- **WHEN** the lock's root names an input of type `tarball` at `https://example.invalid/rex.tar.gz`
- **THEN** it is an unread declaration whose reason names the type `tarball`, and it is no dependency
