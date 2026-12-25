## ADDED Requirements

### Requirement: A GitHub release's file names its repository and its tag

An address `https://github.com/<owner>/<repo>/releases/download/<tag>/<file>`,
with no query or fragment, SHALL name the file of a release, whatever
`<file>` is named. Where the tag has a prefix other than `v`, it SHALL do
so only where the `[[timber]]` entry that names the repository closest
names the component of that prefix, as `cli` of `cli-v1.2.3`. An input at
any other address on `github.com` SHALL be unread, naming its type.

#### Scenario: A file named for neither

- **WHEN** a `flake: false` input is at `https://github.com/acme/cli/releases/download/v1.2.3/linux-amd64.zip`, and no entry of `.config/headwater.toml` names `pkg:github/acme/cli`
- **THEN** it is a declaration of `pkg:github/acme/cli`, pinned at `1.2.3`

#### Scenario: A component's tag that the binding names

- **WHEN** a `flake: false` input is at `https://github.com/acme/tools/releases/download/cli-v1.2.3/cli-x86_64-linux.tar.gz`, and `.config/headwater.toml` names `pkg:github/acme/tools` for timber's `stable` of the component `cli`
- **THEN** it is a declaration of `pkg:github/acme/tools`, pinned at `1.2.3` under the tag scheme `cli-v`

#### Scenario: A component's tag that the binding does not name

- **WHEN** a `flake: false` input is at the same address, and `.config/headwater.toml` names no entry for `pkg:github/acme/tools`, or a `[[timber]]` entry with no `component` or the component `server`, or a `[[git]]` entry
- **THEN** it is an unread declaration whose reason names the type `tarball`

#### Scenario: Other addresses on GitHub

- **WHEN** a `flake: false` input is at `https://github.com/acme/cli/releases/latest/download/cli-x86_64-linux.tar.gz`, at `https://github.com/acme/cli/archive/refs/tags/v1.2.3.tar.gz`, or at `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz?raw=1`
- **THEN** it is an unread declaration whose reason names the type `tarball`

### Requirement: A file named for its version moves with its tag

Where an archive input's file name holds the version that its tag spells,
its move SHALL write the new version there too, in the same edit. A longer
number that holds those digits SHALL stay as it is. The move SHALL be none
where such a name holds a character other than an ASCII letter, a digit,
`.`, `_`, `+`, `~`, `%`, `@` or `-`, since its text stands in a command
(66, C.2).

#### Scenario: The version in the file's name

- **WHEN** the address of `cli-x86_64-linux` is `https://github.com/acme/cli/releases/download/v1.2.3/cli-1.2.3-x86_64-linux.tar.gz`, its one claim is `flake.nix:9`, and its move to `1.3.0` is asked for with the tag `v1.3.0` attested
- **THEN** the move is `sed -i.orig -E -e '9s#([/=])v1\.2\.3/cli-1\.2\.3-x86_64-linux\.tar\.gz([^A-Za-z0-9._@+-]|$)#\1v1.3.0/cli-1.3.0-x86_64-linux.tar.gz\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: A longer number

- **WHEN** the address is `https://github.com/acme/cli/releases/download/v1.2.3/cli-11.2.30.tar.gz`, claimed at `flake.nix:9`, and its move to `1.3.0` is asked for with the tag `v1.3.0` attested
- **THEN** the move's one edit is `9s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#`, and the file's name stays `cli-11.2.30.tar.gz`

#### Scenario: A name that a command cannot hold

- **WHEN** the address is `https://github.com/acme/cli/releases/download/v1.2.3/cli-1.2.3-$(id).tar.gz`, claimed at `flake.nix:9`, and its move to `1.3.0` is asked for with the tag `v1.3.0` attested
- **THEN** the input is pinned at `1.2.3`, and the move is none

### Requirement: The inputs of one dependency at a tag move in one command

The moves of a dependency's inputs of `flake.nix` that are pinned at a tag
SHALL be one command: one `sed` with the edits of each input, in the lock's
order of the inputs, and then one `nix flake lock`. Where one of them
spells no move, the dependency SHALL have none (66, C.2).

#### Scenario: A source and three files

- **WHEN** `cli` is on GitHub at the ref `v1.2.3`, claimed at `flake.nix:4`, its files for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux` are at the tag `v1.2.3`, claimed at `flake.nix:7`, `flake.nix:11` and `flake.nix:15`, and the moves to `1.3.0` are asked for with the tag `v1.3.0` attested
- **THEN** they are the one command `sed -i.orig -E -e '4s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '7s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '11s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' -e '15s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: Two inputs on one line

- **WHEN** `flake.nix:4` gives the addresses of two files of `cli`, each at the tag `v1.2.3`, and the moves to `1.3.0` are asked for with the tag `v1.3.0` attested
- **THEN** the command holds two edits of line 4, and running its `sed` leaves both addresses at `v1.3.0`

#### Scenario: One input that no line names

- **WHEN** `flake.nix` gives the address of one of the three files on no line
- **THEN** the dependency has no move

## MODIFIED Requirements

### Requirement: An archive input is a declaration of its tool

An input whose node the lock records as `flake: false`, its original of
type `tarball` or `file`, SHALL be an archive input where its address
names a file of a tool's release, on GitHub or on timber's registry, at a
tag that spells a version as a ref does. It SHALL be a declaration of
`pkg:github/<owner>/<repo>`, both lowercased, located and labelled as any
input is, that says its address
(2, C.2; `a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names`).

#### Scenario: flume's archive for one system

- **WHEN** the lock's root names the input `flume-aarch64-darwin`, whose node records `flake: false` and the original `{"type": "tarball", "url": "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz"}`
- **THEN** it is a declaration of `pkg:github/boomdrivedev/flume` at `flake.lock#/nodes/flume-aarch64-darwin`, under the label `flume-aarch64-darwin`, saying `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz`

#### Scenario: A file of a GitHub release

- **WHEN** the lock's root names the input `cli-x86_64-linux`, whose node records `flake: false` and is of type `tarball` at `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz`
- **THEN** it is a declaration of `pkg:github/acme/cli` at `flake.lock#/nodes/cli-x86_64-linux`, under the label `cli-x86_64-linux`, pinned at `1.2.3` under the tag scheme `v`, saying that address

#### Scenario: An address that names no version

- **WHEN** an input whose node records `flake: false` is of type `tarball` at `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/latest/flume-aarch64-darwin.tar.gz`
- **THEN** it is an unread declaration whose reason names the type `tarball`

#### Scenario: A tarball read as a flake

- **WHEN** an input of type `tarball` at `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz` has a node that records no `flake: false`
- **THEN** it is an unread declaration whose reason names the type `tarball`

### Requirement: An archive input's claims are the lines that give its address

Each archive input's claims SHALL be the lines of `flake.nix`, as
`flake.nix:<line>`, that hold its address from `/<owner>/<repo>/` on, as the lock records it, with
regard to case (C.2).

#### Scenario: Two systems' archives on two lines

- **WHEN** `flake.nix` gives the address of `flume-aarch64-darwin` on line 44 and the address of `flume-x86_64-linux` on line 52
- **THEN** the claims of `flume-aarch64-darwin` are `flake.nix:44` alone

#### Scenario: A file of a GitHub release

- **WHEN** `flake.nix` gives `tarball+https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz` on line 9 and `https://github.com/acme/cli/releases/download/v1.2.3/cli-aarch64-darwin.tar.gz` on line 13
- **THEN** the claims of the input that the lock records at `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz` are `flake.nix:9` alone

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

#### Scenario: A file of a GitHub release

- **WHEN** the address of `cli-x86_64-linux` is `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz`, its one claim is `flake.nix:9`, and its move to `1.3.0` is asked for with the tag `v1.3.0` attested
- **THEN** the move is `sed -i.orig -E -e '9s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

### Requirement: An archive's file is named for its repository or its component

On timber's registry, at `https://<host>/<root>/<owner>/<repo>/<tag>/<file>`,
`<file>` SHALL begin with `<repo>-`, or with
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

- **WHEN** a `flake: false` input is at `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz`, and the binding names `pkg:github/acme/cli` for timber's `stable` of the component `server`
- **THEN** it is a declaration of `pkg:github/acme/cli`, pinned at `1.2.3`, since the name of a GitHub release's file is not asked

#### Scenario: A checkout's reading under its binding

- **WHEN** a checkout holds `.config/headwater.toml`, which names `pkg:github/boomdrivedev/boomdrive-cloud` for timber's `stable` of the component `boomdrive`, and a `flake.lock` whose root names `boomdrive-aarch64-darwin` at the closed binary's address
- **THEN** the reading of the checkout holds `pkg:github/boomdrivedev/boomdrive-cloud`, pinned at `1.4.0`, and no unread declaration
