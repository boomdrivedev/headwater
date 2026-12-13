## ADDED Requirements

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

## MODIFIED Requirements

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
