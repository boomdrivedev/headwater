## MODIFIED Requirements

### Requirement: An input on GitHub has a Package URL identity

An input whose original reference the lock records as of type `github`
SHALL have the identity `pkg:github/<owner>/<repo>`, both lowercased. An
input of any other type that is no archive input, or naming no owner and
repository, SHALL be reported unread, naming its type or what it lacks
(1, 2, C.1, C.2).

#### Scenario: A tarball input

- **WHEN** the lock's root names an input of type `tarball` at `https://example.invalid/rex.tar.gz`
- **THEN** it is an unread declaration whose reason names the type `tarball`, and it is no dependency

## ADDED Requirements

### Requirement: An archive input is a declaration of its tool

An input whose node the lock records as `flake: false`, its original of
type `tarball` or `file` at an `https` address whose path ends
`/<owner>/<repo>/<tag>/<file>`, where `<tag>` spells a version as a ref
does and `<file>` begins with `<repo>-`, SHALL be an archive input: a
declaration of `pkg:github/<owner>/<repo>`, both lowercased, located and
labelled as any input is, that says its address (2, C.2;
`the-flakes-set-is-each-tool-at-a-release-tag`).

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

### Requirement: An archive input is pinned at the version its address names

An archive input's pin SHALL be the version that its address's tag
spells, in Semantic Versioning's normal spelling, and the text before
the tag's first digit SHALL be its tag scheme, as for a ref on GitHub.
An archive input SHALL carry no revision (3, C.1, C.2; `pin`).

#### Scenario: flume's archive at v0.56.0

- **WHEN** the address of `flume-aarch64-darwin` names the tag `v0.56.0`
- **THEN** its pin is `0.56.0`, its tag scheme's prefix is `v`, and its declaration carries no revision

### Requirement: An archive input's claims are the lines that give its address

Each archive input's claims SHALL be the lines of `flake.nix`, as
`flake.nix:<line>`, that hold the last four parts of its address,
`/<owner>/<repo>/<tag>/<file>`, as the lock records them (C.2).

#### Scenario: Two systems' archives on two lines

- **WHEN** `flake.nix` gives the address of `flume-aarch64-darwin` on line 44 and the address of `flume-x86_64-linux` on line 52
- **THEN** the claims of `flume-aarch64-darwin` are `flake.nix:44` alone

### Requirement: A tool's archives and its source are one dependency

A tool's archive inputs and its input on GitHub SHALL be declarations
of one dependency, the tool's, whose pin is the oldest of their pins
(2, 3, 4; `the-flakes-set-is-each-tool-at-a-release-tag`).

#### Scenario: flume's source and its three archives

- **WHEN** the lock's root names `flume`, on GitHub at the ref `v0.56.0`, and the archive inputs `flume-aarch64-darwin`, `flume-aarch64-linux` and `flume-x86_64-linux`, each at the tag `v0.56.0`
- **THEN** `pkg:github/boomdrivedev/flume` is one dependency of four declarations, pinned at `0.56.0`

#### Scenario: An archive left behind

- **WHEN** `flume` records the ref `v0.57.0`, and the address of `flume-aarch64-linux` names the tag `v0.56.0`
- **THEN** flume is pinned at `0.56.0`

### Requirement: An archive input moves by its claims and its lock

The move of an archive input to a release SHALL edit each of its claims'
lines from its address's tag to the release's tag, the tag chosen as for
an input on GitHub, then lock:
`sed -i.orig -E -e '<line>s#([/=])<tag>([^A-Za-z0-9._@+-]|$)#\1<release tag>\2#' flake.nix && rm flake.nix.orig && nix flake lock`.
It SHALL be none where the input has no claim or no tag is attested
(66, C.2).

#### Scenario: flume's archive to 0.57.0

- **WHEN** the address of `flume-aarch64-darwin` names the tag `v0.56.0`, its one claim is `flake.nix:44`, and its move to `0.57.0` is asked for with the tag `v0.57.0` attested
- **THEN** the move is `sed -i.orig -E -e '44s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: No tag attested

- **WHEN** the move of `flume-aarch64-darwin`, claimed at `flake.nix:44`, to `0.57.0` is asked for with no tag attested
- **THEN** the move is none

#### Scenario: An address named on no line

- **WHEN** `flake.nix` gives the address of `flume-aarch64-darwin` on no line, and its move to `0.57.0` is asked for with the tag `v0.57.0` attested
- **THEN** the move is none
