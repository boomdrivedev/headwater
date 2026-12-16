## MODIFIED Requirements

### Requirement: The bump attests the tag of a timber channel's head

When it spells the moves of a dependency whose dependency channel is a
`[[timber]]` entry, the bump SHALL take as attested the tag that the
dependency's tag scheme spells for the release, the tag that the timber
lookup attests for the channel's head. It SHALL attest no tag for any
other dependency (66, C.3;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A flake input at a tag on stable

- **WHEN** the checkout's `flake.lock` pins sluice by the input `sluice` at the ref `v0.97.2`, claimed at `flake.nix:42`, the binding names sluice for timber's `stable`, and the parameters name sluice 0.97.5
- **THEN** the bump's move for sluice is `sed -i.orig -E -e '42s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock`, which it runs once `stable`'s head is 0.97.5

#### Scenario: A flake input at a tag on no channel

- **WHEN** the checkout's `flake.lock` pins `pkg:github/acme/cli` by the input `cli` at the ref `v1.2.3`, claimed at `flake.nix:4`, no entry names it, and the parameters name it at 1.3.0
- **THEN** the bump names cli not moved, its declaration `flake.lock#/nodes/cli` spelling no move, and asks no channel about it

#### Scenario: The closed binary on stable

- **WHEN** the checkout's `flake.lock` pins boomdrive-cloud by the archive input `boomdrive-aarch64-darwin` at the tag `boomdrive-v1.4.0`, claimed at `flake.nix:60`, the binding names boomdrive-cloud for timber's `stable` of the component `boomdrive`, and the parameters name boomdrive-cloud 1.5.0
- **THEN** the bump's move for boomdrive-cloud is `sed -i.orig -E -e '60s#([/=])boomdrive-v1\.4\.0([^A-Za-z0-9._@+-]|$)#\1boomdrive-v1.5.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`, which it runs once `stable`'s head of `boomdrive` is 1.5.0

#### Scenario: A third party's input beside a family tool

- **WHEN** the checkout's `flake.lock` pins flume at `v0.56.0` by the input `flume`, claimed at `flake.nix:40`, and its archive input `flume-aarch64-darwin`, claimed at `flake.nix:44`, and pins `pkg:github/acme/cli` by the input `cli` at the ref `v1.2.3`, claimed at `flake.nix:4`; the binding names `pkg:github/boomdrivedev/` for timber's `stable`; and the parameters name flume 0.57.0 and cli 1.3.0
- **THEN** the bump's moves for flume edit `flake.nix:40` and `flake.nix:44` alone, it names cli not moved, its declaration `flake.lock#/nodes/cli` spelling no move, and it asks `stable` about flume alone
