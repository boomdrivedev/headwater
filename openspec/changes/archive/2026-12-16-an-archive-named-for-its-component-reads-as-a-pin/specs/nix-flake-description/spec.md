## MODIFIED Requirements

### Requirement: An archive input is a declaration of its tool

An input whose node the lock records as `flake: false`, its original of
type `tarball` or `file` at an `https` address whose path ends
`/<owner>/<repo>/<tag>/<file>`, where `<tag>` spells a version as a ref
does and `<file>` is named for its repository or its component, SHALL
be an archive input: a declaration of `pkg:github/<owner>/<repo>`, both
lowercased, located and labelled as any input is, that says its address
(2, C.2; `the-flakes-set-is-each-tool-at-a-release-tag`).

#### Scenario: flume's archive for one system

- **WHEN** the lock's root names the input `flume-aarch64-darwin`, whose node records `flake: false` and the original `{"type": "tarball", "url": "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz"}`
- **THEN** it is a declaration of `pkg:github/boomdrivedev/flume` at `flake.lock#/nodes/flume-aarch64-darwin`, under the label `flume-aarch64-darwin`, saying `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz`

#### Scenario: A file of a GitHub release

- **WHEN** an input whose node records `flake: false` is of type `tarball` at `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz`
- **THEN** it is an unread declaration whose reason names the type `tarball`: the repository its address's last four parts name is `download`, and its file is not named for it

#### Scenario: An address that names no version

- **WHEN** an input whose node records `flake: false` is of type `tarball` at `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/latest/flume-aarch64-darwin.tar.gz`
- **THEN** it is an unread declaration whose reason names the type `tarball`

#### Scenario: A tarball read as a flake

- **WHEN** an input of type `tarball` at `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz` has a node that records no `flake: false`
- **THEN** it is an unread declaration whose reason names the type `tarball`

## ADDED Requirements

### Requirement: An archive's file is named for its repository or its component

An archive input's `<file>` SHALL begin with `<repo>-`, or with
`<component>-` where the entry of `.config/headwater.toml` that names
`pkg:github/<owner>/<repo>` closest is a `[[timber]]` entry whose
`component` is `<component>`. An input whose file is named for neither
SHALL be unread, its reason naming its type (C.2, C.3).

#### Scenario: The closed binary, named for its component

- **WHEN** `.config/headwater.toml` names `pkg:github/boomdrivedev/boomdrive-cloud` for timber's `stable` of the component `boomdrive`, and the lock's root names the input `boomdrive-aarch64-darwin`, whose node records `flake: false` and the original `{"type": "tarball", "url": "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/boomdrive-v1.4.0/boomdrive-aarch64-darwin.tar.gz"}`
- **THEN** it is a declaration of `pkg:github/boomdrivedev/boomdrive-cloud` at `flake.lock#/nodes/boomdrive-aarch64-darwin`, under the label `boomdrive-aarch64-darwin`, pinned at `1.4.0` under the tag scheme `boomdrive-v`, with no revision

#### Scenario: A file of a component the binding does not name

- **WHEN** the lock's root names the input `boomdrive-aarch64-darwin` at the same address, and `.config/headwater.toml` names no entry for `pkg:github/boomdrivedev/boomdrive-cloud`, or a `[[timber]]` entry with no `component` or the component `control-plane`, or a `[[git]]` entry
- **THEN** it is an unread declaration whose reason names the type `tarball`

#### Scenario: A GitHub release's file under a binding that names its component

- **WHEN** an input whose node records `flake: false` is of type `tarball` at `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz`, or at `https://github.com/acme/tools/releases/download/cli-v1.2.3/cli-x86_64-linux.tar.gz`, and `.config/headwater.toml` names `pkg:github/acme/cli` and `pkg:github/acme/tools` for timber's `stable` of the component `cli`
- **THEN** it is an unread declaration whose reason names the type `tarball`: the repository its address's last four parts name is `download`, which no entry names, and its file is not named for it

#### Scenario: A checkout's reading under its binding

- **WHEN** a checkout holds `.config/headwater.toml`, which names `pkg:github/boomdrivedev/boomdrive-cloud` for timber's `stable` of the component `boomdrive`, and a `flake.lock` whose root names `boomdrive-aarch64-darwin` at the closed binary's address
- **THEN** the reading of the checkout holds `pkg:github/boomdrivedev/boomdrive-cloud`, pinned at `1.4.0`, and no unread declaration
