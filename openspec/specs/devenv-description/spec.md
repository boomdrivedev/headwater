# devenv-description Specification

## Purpose
The devenv dependency description: each input of the root of a
repository's `devenv.lock` as a dependency, with its identity, pin,
revision, label and claims in `devenv.yaml`, read from the lock alone
with no Nix evaluated, and the move of an input at a tag or on a branch.

## Requirements

### Requirement: Each root input of devenv.lock is a declaration

The description SHALL read each input of the lock's root node as one
declaration, located at `devenv.lock#/nodes/<node>`, labelled by the
input's name, and SHALL read no input that follows another's, whose
target is a path rather than a node's name (1, 53).

#### Scenario: The schema sets and a followed input

- **WHEN** `devenv.lock`'s root names the inputs `nixpkgs`, `schemas` and `followed`, and `followed` names the path `["git-hooks", "nixpkgs"]`
- **THEN** `schemas` is declared at `devenv.lock#/nodes/schemas` under the label `schemas`, and no declaration is read for `followed`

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

### Requirement: The pin is the version the ref spells as a tag

The pin SHALL be the version the input's recorded ref spells as a tag,
in Semantic Versioning's normal spelling, and the text before its first
digit SHALL be the dependency's tag scheme. The pin SHALL be unknown,
with why, where the ref spells no version, as a branch does, or the
input names a revision or no ref (3).

#### Scenario: A tag ref

- **WHEN** the input `sluice` records the ref `v0.97.2`
- **THEN** its pin is `0.97.2` and its tag scheme's prefix is `v`

#### Scenario: A revision

- **WHEN** the input `schemas` records the revision `3713d3138a934704e357f70c646e2c693f96c8ba` and no ref
- **THEN** its pin is unknown, naming the revision

### Requirement: The revision the lock records

Each declaration SHALL carry the commit its lock node records as its
locked `rev`, whatever its pin, so a branch can be asked about it; and
none where the node records none (`pin`).

#### Scenario: The schema sets at a revision

- **WHEN** the input `schemas` records the locked `rev` `3713d3138a934704e357f70c646e2c693f96c8ba`
- **THEN** its declaration carries the revision `3713d3138a934704e357f70c646e2c693f96c8ba`

### Requirement: The claims are the lines of devenv.yaml that give the URL

Each declaration's claims SHALL be the lines of `devenv.yaml`, as
`devenv.yaml:<line>`, that name the input's `github:<owner>/<repo>` URL
with the repository's name ending there, read without regard to case. An
input `devenv.yaml` names on no line, as devenv's own, SHALL have no
claim.

#### Scenario: The schema sets' URL

- **WHEN** `devenv.yaml` gives `url: github:boomdrivedev/schemas/3713d3138a934704e357f70c646e2c693f96c8ba` on line 15
- **THEN** the claims of `schemas` are `devenv.yaml:15` alone

#### Scenario: An input devenv adds

- **WHEN** `devenv.lock`'s root names the input `devenv`, which `devenv.yaml` names on no line
- **THEN** `devenv` is declared with no claim

### Requirement: A lock that does not parse is unread

A `devenv.lock` that does not parse, or holds no nodes or no root
inputs, SHALL be one unread declaration at `devenv.lock` with the
reason, never a set of unknown pins. A repository that tracks no
`devenv.lock` SHALL not bind the description (1, 51).

#### Scenario: A broken lock

- **WHEN** `devenv.lock` holds text that is not JSON
- **THEN** the description reads no dependency and one unread declaration located at `devenv.lock`

### Requirement: An input pinned at a tag moves by its claims and its lock

The move of an input whose pin is a tag to a release SHALL edit each of
its claims' lines from the ref the lock records to the release's tag,
as the flake description's move does, and then lock the one input:
`sed -i.orig -E -e '<line>s#([/=])<ref>([^A-Za-z0-9._@+-]|$)#\1<tag>\2#' devenv.yaml && rm devenv.yaml.orig && devenv update <input>` (66).

#### Scenario: A tag ref on one line

- **WHEN** the input `sluice` records the ref `v0.97.2`, its one claim is `devenv.yaml:9`, and its move to `0.97.5` is asked for with the tag `v0.97.5` attested
- **THEN** the move is `sed -i.orig -E -e '9s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' devenv.yaml && rm devenv.yaml.orig && devenv update sluice`

### Requirement: An input on a branch moves to a commit

The move of an input whose pin is not a tag and whose lock records a
revision, to a commit of forty hexadecimal digits, SHALL be: where the
input names its revision, an edit of each claim's line from that
revision to the commit, then `devenv update <input>`; and where it names
a ref or none, `devenv update <input>` alone (66; `dependency-channel`).

#### Scenario: The schema sets at a revision

- **WHEN** the input `schemas` names the revision `3713d3138a934704e357f70c646e2c693f96c8ba`, its one claim is `devenv.yaml:15`, and its move to `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` is asked for
- **THEN** the move is `sed -i.orig -E -e '15s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas`

#### Scenario: The schema sets at their branch

- **WHEN** the input `schemas` records the ref `stable` and the locked `rev` `3713d3138a934704e357f70c646e2c693f96c8ba`, and its move to `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9` is asked for
- **THEN** the move is `devenv update schemas`

### Requirement: An input moves by no edit it cannot spell

The move SHALL be none where the input's pin is a tag and no lookup
attests a tag for the release that spells a version as a pin's ref
does; where its pin is not a tag and the version is not a commit of
forty hexadecimal digits, or its lock records no revision; and where an
edit is needed and the input has no claim (66).

#### Scenario: A branch moved to a version

- **WHEN** the move of `nixpkgs`, which records the ref `rolling`, to `25.05` is asked for
- **THEN** the move is none

#### Scenario: A revision named on no line

- **WHEN** the input `schemas` names a revision, `devenv.yaml` names its URL on no line, and its move to a commit is asked for
- **THEN** the move is none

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
