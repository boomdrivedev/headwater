## ADDED Requirements

### Requirement: A dependency on a branch is met or moved by its commit

The bump SHALL read a dependency whose dependency channel is a branch
at the commit its locks record. It SHALL meet one pinned at the release
the parameters name, and otherwise run the moves its declarations spell
to that commit, once its channel's head is that release
(`headwater-offers-and-moves-a-pin-only-to-its-channels-head`).

#### Scenario: The schema sets moved to stable's head

- **WHEN** the parameters name `pkg:github/boomdrivedev/schemas` at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, the binding names schemas for the branch `stable`, whose head is that commit, and `devenv.yaml:15` names schemas at `3713d3138a934704e357f70c646e2c693f96c8ba`
- **THEN** the bump runs the move `sed -i.orig -E -e '15s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' devenv.yaml && rm devenv.yaml.orig && devenv update schemas`, and commits `chore(deps): bump schemas from 3713d3138a934704e357f70c646e2c693f96c8ba to 1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`

#### Scenario: The schema sets already at the head

- **WHEN** `devenv.lock` locks schemas at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and the parameters name schemas at that commit
- **THEN** the bump says that the checkout pins schemas at `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and asks no channel about schemas

### Requirement: Each lock of a moved dependency on a branch records its release

After the moves of a dependency on a branch, every declaration's lock
SHALL record the release the parameters name; otherwise the bump SHALL
name the dependency not moved, with the commit its locks record, and
restore its tracked files.

#### Scenario: A branch that moved during the bump

- **WHEN** schemas names the branch `stable` in `flake.nix`, the parameters name `stable`'s head `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and `nix flake update schemas` locks `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00`, a later head
- **THEN** the bump names schemas not moved, its lock recording `c0ffee00c0ffee00c0ffee00c0ffee00c0ffee00` and not `1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9`, and `flake.lock` is as the last commit holds it
