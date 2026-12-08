## MODIFIED Requirements

### Requirement: The move travels in the offer

Each capture SHALL carry, among its facts, the move to its release that
each declaration's ecosystem spells, a flake input's pinned at a tag
among them, and none where none is spelled (66; section 9;
`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

#### Scenario: An npm release outside its range

- **WHEN** `react` is declared at `^18.2.0`, pinned at `18.3.1`, and `19.0.0` is newer
- **THEN** the capture of `19.0.0` carries the move `npm install react@19.0.0`

#### Scenario: A flake input

- **WHEN** a flake pins sluice at the ref `v0.97.2`, claimed at `flake.nix:42`, and 0.97.5 is newer, released at the tag `v0.97.5`
- **THEN** the capture of 0.97.5 carries the move `sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock`
