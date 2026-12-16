## ADDED Requirements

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

### Requirement: A tool's source and its archives move together

The bump SHALL run the move that a tool's input on GitHub and each of
its archive inputs spell, in the lock's order of the inputs, and SHALL
commit them as one commit only where the tool's pin, the oldest of
theirs, is then the release; otherwise it SHALL name the tool not moved
and restore its tracked files
(`the-flakes-set-is-each-tool-at-a-release-tag`).

#### Scenario: flume to stable's head

- **WHEN** the checkout's `flake.lock` pins flume at `v0.56.0` by the input `flume`, claimed at `flake.nix:40`, and by its archive inputs `flume-aarch64-darwin`, `flume-aarch64-linux` and `flume-x86_64-linux`, claimed at `flake.nix:44`, `flake.nix:48` and `flake.nix:52`; the binding names flume for timber's `stable`, whose head is 0.57.0; and the parameters name flume 0.57.0
- **THEN** the bump's moves for flume are four, in that order, each the edit of one input's claim from `v0.56.0` to `v0.57.0` then `nix flake lock`

#### Scenario: Every input reaches the release

- **WHEN** flume's moves leave `flake.lock` recording `flume` at the ref `v0.57.0` and each archive input's address at the tag `v0.57.0`
- **THEN** the bump commits `flake.nix` and `flake.lock` as one commit, `chore(deps): bump flume from 0.56.0 to 0.57.0`

#### Scenario: An archive left behind

- **WHEN** flume's moves leave `flake.lock` recording `flume` and two archive inputs at `v0.57.0`, and the address of `flume-aarch64-linux` at the tag `v0.56.0`
- **THEN** the bump names flume not moved, its pin 0.56.0 short of 0.57.0, and `flake.nix` and `flake.lock` are as the last commit holds them
