## ADDED Requirements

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

The move SHALL be none where the input's pin is unknown, where the input
has no claim, or where no lookup attests a tag for the release that
spells a version as a pin's ref does (66).

#### Scenario: A branch

- **WHEN** the move of `nixpkgs`, which records the ref `nixos-unstable`, to any version is asked for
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
