## MODIFIED Requirements

### Requirement: The move travels in the offer

Each capture SHALL carry, among its facts, the move to its release that
each declaration's ecosystem spells, a flake input's pinned at a tag
among them, and a flake or devenv input's on a branch moved to its
branch's head, and none where none is spelled (66; section 9;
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
