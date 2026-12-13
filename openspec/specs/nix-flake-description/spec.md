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
input of any other type, or naming no owner and repository, SHALL be
reported unread, naming its type or what it lacks (1, 2, C.1, C.2).

#### Scenario: A tarball input

- **WHEN** the lock's root names an input of type `tarball`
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
