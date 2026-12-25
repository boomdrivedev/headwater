# nix-flake-description Specification

## Purpose
The Nix flake dependency description (C.2): each input of the root of a
repository's `flake.lock` as a dependency, with its identity, its pin, its
label and its claims, read from the lock alone with no Nix evaluated.

## Requirements

### Requirement: Each root input is a declaration

The description SHALL read each input of the lock's root node as one
declaration, located at `flake.lock#/nodes/<node>`, labelled by the
input's name, and SHALL read no input that follows another's, whose
target is a path rather than a node's name (C.2, 53).

#### Scenario: A followed input

- **WHEN** the lock's root names the inputs `sluice`, `nixpkgs`, `pinned`, `rex` and `followed`, and `followed` names the path `["sluice", "nixpkgs"]`
- **THEN** no declaration is read for `followed`, and `sluice` is declared at `flake.lock#/nodes/sluice` under the label `sluice`

### Requirement: An input on GitHub has a Package URL identity

An input whose original reference the lock records as of type `github`
SHALL have the identity `pkg:github/<owner>/<repo>`, both lowercased. An
input of any other type that is no archive input, or naming no owner and
repository, SHALL be reported unread, naming its type or what it lacks
(1, 2, C.1, C.2).

#### Scenario: A tarball input

- **WHEN** the lock's root names an input of type `tarball` at `https://example.invalid/rex.tar.gz`
- **THEN** it is an unread declaration whose reason names the type `tarball`, and it is no dependency

### Requirement: The pin is the version the ref spells as a tag

The pin SHALL be the version the input's recorded ref spells as a tag,
in Semantic Versioning's normal spelling, and the text before its first
digit SHALL be the dependency's tag scheme. The pin SHALL be unknown, with
why, where the ref spells no version, as a branch does, or the input names
a revision or no ref (3, C.1, C.2).

#### Scenario: A tag ref

- **WHEN** the input `sluice` records the ref `v0.97.2`
- **THEN** its pin is `0.97.2` and its tag scheme's prefix is `v`

#### Scenario: A prefixed tag ref

- **WHEN** an input records the ref `cli-v1.2.3`
- **THEN** its pin is `1.2.3` and its tag scheme's prefix is `cli-v`

#### Scenario: A branch or a revision

- **WHEN** `nixpkgs` records the ref `nixos-unstable` and another input records only a revision
- **THEN** each pin is unknown, the first naming `nixos-unstable` and the second naming the revision

### Requirement: The claims are the lines of flake.nix that give the URL

Each declaration's claims SHALL be the lines of `flake.nix`, as
`flake.nix:<line>`, that name the input's `github:<owner>/<repo>` URL with
the repository's name ending there, read without regard to case
(vocabulary: claims; C.2).

#### Scenario: A longer name is no claim

- **WHEN** `flake.nix` names `github:boomdrivedev/sluice/v0.97.2` on line 3 and `github:boomdrivedev/sluice-extra` on line 4
- **THEN** the claims of `sluice` are `flake.nix:3` alone

### Requirement: A lock that does not parse is unread

A `flake.lock` that does not parse, or holds no nodes or no root inputs,
SHALL be one unread declaration at `flake.lock` with the reason, never a
set of unknown pins. A repository with no `flake.lock` SHALL not bind the
description (1, 51, C.2).

#### Scenario: A broken lock

- **WHEN** `flake.lock` holds text that is not JSON
- **THEN** the description reads no dependency and one unread declaration located at `flake.lock`

### Requirement: Declarations of one identity are one dependency

Declarations of one identity SHALL be one dependency, wherever they sit.
Its pin SHALL be the oldest of its declarations' pins, and unknown, naming
why, where any declaration's pin is unknown or two pins cannot be ordered
(2, 3, 4).

#### Scenario: Two known pins

- **WHEN** one identity is declared at `3.2.0` and at `3.1.0`
- **THEN** it is one dependency with both declarations, and its pin is `3.1.0`

#### Scenario: Pins that cannot be ordered

- **WHEN** one identity is declared at `2026.10` and at `2026.9`
- **THEN** its pin is unknown, saying the two cannot be ordered

### Requirement: An input pinned at a tag moves by its claims and its lock

The move of an input whose pin is a tag to a release SHALL edit each of
its claims' lines from the ref the lock records to the release's tag and
then lock: `sed -i.orig -E -e '<line>s#([/=])<ref>([^A-Za-z0-9._@+-]|$)#\1<tag>\2#' flake.nix && rm flake.nix.orig && nix flake lock`,
one `-e` for each claim in its order, each `.` and `+` of the ref
escaped (66, C.2; `headwaters-plugin-carries-the-whole-update-path-as-one-package`).

#### Scenario: A tag ref on one line

- **WHEN** the input `sluice` records the ref `v0.97.2`, its one claim is `flake.nix:3`, and its move to `0.97.5` is asked for with the tag `v0.97.5` attested
- **THEN** the move is `sed -i.orig -E -e '3s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: A prefixed tag on two lines

- **WHEN** the input `cli` records the ref `cli-v1.2.3`, its claims are `flake.nix:4` and `flake.nix:9`, and its move to `1.3.0` is asked for with the tag `cli-v1.3.0` attested
- **THEN** the move is `sed -i.orig -E -e '4s#([/=])cli-v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1cli-v1.3.0\2#' -e '9s#([/=])cli-v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1cli-v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: A ref with build metadata

- **WHEN** the input `tool` records the ref `v2.0.0+nix.1`, its one claim is `flake.nix:7`, and its move to `2.1.0` is asked for with the tag `v2.1.0` attested
- **THEN** the move is `sed -i.orig -E -e '7s#([/=])v2\.0\.0\+nix\.1([^A-Za-z0-9._@+-]|$)#\1v2.1.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

### Requirement: The tag is one that the release's lookups attest

The tag an input moves to SHALL be the one its tag scheme spells for the
release where a lookup attests that tag, and otherwise the first tag a
lookup attests for the release that spells a version as a pin's ref
does, so the move names a tag upstream published (3, C.2, C.3).

#### Scenario: A tag of another spelling

- **WHEN** the input `sluice` records the ref `v0.97.2`, its one claim is `flake.nix:3`, and its move to `0.98.0` is asked for with the tag `0.98.0` alone attested
- **THEN** the move is `sed -i.orig -E -e '3s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\10.98.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: The scheme's tag among others

- **WHEN** the input `sluice` records the ref `v0.97.2`, and its move to `0.97.5` is asked for with the tags `0.97.5` and `v0.97.5` attested, in that order
- **THEN** the move names the tag `v0.97.5`

### Requirement: An input moves by no edit it cannot spell

The move SHALL be none where the input's pin is a tag and the input has
no claim, or no lookup attests a tag for the release that spells a
version as a pin's ref does; where its pin is not a tag and the version
is not a commit of forty hexadecimal digits, or its lock records no
revision; and where it names a revision and has no claim (66).

#### Scenario: A branch

- **WHEN** the move of `nixpkgs`, which records the ref `nixos-unstable`, to `25.05` is asked for
- **THEN** the move is none

#### Scenario: An input named on no line

- **WHEN** `flake.nix` gives `sluice`'s input as an attribute set of `owner`, `repo` and `ref`, so it has no claim, and its move to `0.97.5` is asked for with the tag `v0.97.5` attested
- **THEN** the move is none

#### Scenario: No tag attested

- **WHEN** the move of `sluice`, which records the ref `v0.97.2` and claims `flake.nix:3`, to `0.97.5` is asked for with no tag attested
- **THEN** the move is none

#### Scenario: A tag a ref cannot spell

- **WHEN** the move of `cli`, which records the ref `cli-v1.2.3` and claims `flake.nix:4`, to `1.3.0` is asked for with the tag `cli/v1.3.0` alone attested
- **THEN** the move is none

#### Scenario: A revision named on no line

- **WHEN** the input `schemas` names a revision, `flake.nix` gives it as an attribute set, so it has no claim, and its move to a commit is asked for
- **THEN** the move is none

### Requirement: The revision the lock records

Each declaration SHALL carry the commit its lock node records as its
locked `rev`, whatever its pin, so a branch can be asked about it; and
none where the node records none (C.2; `pin`).

#### Scenario: An input on a branch

- **WHEN** the input `schemas` records the ref `stable` and the locked `rev` `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`
- **THEN** its pin is unknown, naming `stable`, and its declaration carries the revision `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`

#### Scenario: An input at a tag

- **WHEN** the input `sluice` records the ref `v0.97.2` and the locked `rev` `5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f`
- **THEN** its pin is `0.97.2`, and its declaration carries the revision `5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f`

### Requirement: An input on a branch moves to a commit

The move of an input whose pin is not a tag and whose lock records a
revision, to a commit of forty hexadecimal digits, SHALL be: where the
input names its revision, an edit of each claim's line from that
revision to the commit, then `nix flake lock`; and where it names a ref
or none, `nix flake update <input>` alone, which locks the input anew
(66; `dependency-channel`).

#### Scenario: The schema sets at a revision

- **WHEN** the input `schemas` names the revision `3713d3138a934704e357f70c646e2c693f96c8ba`, its one claim is `flake.nix:12`, and its move to `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` is asked for
- **THEN** the move is `sed -i.orig -E -e '12s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: The schema sets at their branch

- **WHEN** the input `schemas` records the ref `stable` and the locked `rev` `3713d3138a934704e357f70c646e2c693f96c8ba`, and its move to `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` is asked for
- **THEN** the move is `nix flake update schemas`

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
`flake.nix:<line>`, that hold its address from `/<owner>/<repo>/` on, as the lock records it, with
regard to case (C.2).

#### Scenario: Two systems' archives on two lines

- **WHEN** `flake.nix` gives the address of `flume-aarch64-darwin` on line 44 and the address of `flume-x86_64-linux` on line 52
- **THEN** the claims of `flume-aarch64-darwin` are `flake.nix:44` alone

#### Scenario: A file of a GitHub release

- **WHEN** `flake.nix` gives `tarball+https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz` on line 9 and `https://github.com/acme/cli/releases/download/v1.2.3/cli-aarch64-darwin.tar.gz` on line 13
- **THEN** the claims of the input that the lock records at `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz` are `flake.nix:9` alone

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
