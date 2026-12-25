## MODIFIED Requirements

### Requirement: An archive input is a pin held to its tool's channel

Each archive input of a flake SHALL be a pin of its tool, held to the
tool's dependency channel by its version as an input at a tag is, and
given with its own location
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: flume's source and its archives on stable

- **WHEN** the binding names flume for timber's `stable`, which was promoted to `0.56.0`, and `flake.lock` pins flume at `v0.56.0` by the input `flume` and by its archive inputs `flume-aarch64-darwin`, `flume-aarch64-linux` and `flume-x86_64-linux`
- **THEN** the check holds four pins of flume by `stable`, one at each input's location, `flake.lock#/nodes/flume-aarch64-darwin` among them

#### Scenario: An archive only beta held

- **WHEN** the address of `flume-aarch64-linux` names the tag `v0.57.0`, which only `beta` held, and `stable`'s head is `0.56.0`
- **THEN** the pin at `flake.lock#/nodes/flume-aarch64-linux` is refused, naming it by its label: `flume-aarch64-linux's stable never held 0.57.0; its head is 0.56.0`, and the check fails

#### Scenario: A file of a GitHub release

- **WHEN** the binding names `pkg:github/acme/cli` for timber's `stable`, which held 1.2.3 and never 1.3.0, and `flake.lock` takes cli's file for `x86_64-linux` at `https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz`
- **THEN** the pin at `flake.lock#/nodes/cli-x86_64-linux` is refused, since `stable` never held 1.3.0, and the check fails

#### Scenario: A file of a tool with no channel

- **WHEN** no entry of the binding names `pkg:github/acme/cli`
- **THEN** the check asks nothing about cli, counts it among the dependencies with no dependency channel, and fails nothing for it
