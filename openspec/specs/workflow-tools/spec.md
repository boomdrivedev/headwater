# workflow-tools Specification

## Purpose
The tools that each job of headwater's GitHub workflows gets, and where
it gets them: each family tool by one step of its own action, Nix in no
job, and the checks that need Nix or the devenv shell on a host, in the
gate.

## Requirements

### Requirement: A family tool runs in a workflow only as one step of its own action

The job `timber` of `timber.yml` SHALL run timber by its one step. The
job `run` of `sluice.yml` and the job `checks` of `sluice-pr.yml` SHALL
each run sluice by one step of sluice-action at its release v1.0.0, named
by its full hash. No step but the sign jobs' SHALL install a family tool
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`,
`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@dead0e25f435`).

#### Scenario: The run jobs

- **WHEN** the jobs `timber`, `run` and `checks` are read
- **THEN** each runs its tool by one step of the tool's own action, sluice's as `boomdrivedev/sluice-action@1d8f0b597d684172bf3a7cf15592889d1210b481`, which installs sluice's fix build `sluice-a70d071`, and the run job's other step, between its two `# sluice:` lines, is timber-action's push

### Requirement: The job timber runs timber-action by its major version or a fix build's commit

The one step of the job `timber` of `timber.yml` SHALL be
`boomdrivedev/timber-action` named by its major version, `@v1`, or, in a
workflow that a stuck version stops, by the full hash of its fix build's
commit
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).

#### Scenario: The job timber

- **WHEN** the job `timber` is read
- **THEN** its one step is `boomdrivedev/timber-action` at `@v1`, or, while v1 is stuck, at the full hash of its fix build's commit

### Requirement: The sign jobs install sluice's fix build, checked by its SHA-256

The jobs `sign` and `sign-head` of `sluice.yml` SHALL install
`sluice-a70d071` themselves, by `curl` from its GitHub release, checked
by its SHA-256 before it is extracted, since each keeps its record step
with the App's id and key from the environment `sluice`: the person,
2026-12-17, "the sign job keeps today's record step".

#### Scenario: The workflows as they land

- **WHEN** `grep -rnE 'curl|install-nix-action|TIMBER_REGISTRY' .github/workflows` runs
- **THEN** it finds the `registry` lines of timber-action's step in `timber.yml` and of its push step in `sluice.yml`, the one input timber-action's current major requires, and the `curl` of `sluice-a70d071` in the jobs `sign` and `sign-head`, and nothing else

#### Scenario: A sign job's fix build that is not the one named

- **WHEN** the archive that a sign job downloads has a SHA-256 other than the one the step names
- **THEN** the step fails, naming the SHA-256 it found and the one it names, and extracts nothing

### Requirement: No workflow installs Nix

No job of headwater's workflows SHALL install Nix, Cachix or devenv,
enter a shell that Nix builds, or run `nix`: no job builds a Nix
package
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`).
`root:release` SHALL fail naming each workflow with a line, outside a
comment, that installs Nix or takes a Nix cache.

#### Scenario: The workflows as they land

- **WHEN** each workflow under `.github/workflows` is read
- **THEN** no step installs Nix, Cachix or devenv, or runs `nix`, `nix-shell` or `devenv`

#### Scenario: A workflow that installs Nix

- **WHEN** `root:release-cases` gives a copy of the tree whose `sluice-pr.yml` holds a step of `cachix/install-nix-action`
- **THEN** `root:release` fails over it, naming `.github/workflows/sluice-pr.yml`

### Requirement: The flake's package builds in main's gate on a host

The task `nix:build` SHALL build the flake's package `.#default` and
fail where its `headwater --version` does not name the commit that the
gate's checkout is at. It SHALL be in no layer, and main's gate SHALL
require it by name on main's system, `macos-arm64`, which deneb's
signer claims, where Nix is. It SHALL never replay a cached run.

#### Scenario: main's gate

- **WHEN** sluice gates a candidate onto main
- **THEN** it runs `nix:build` on deneb, which builds the flake's package and passes where `headwater --version` names the candidate's commit

### Requirement: The gate runs the fast checks on a host

Every branch's gate SHALL require the tasks tagged `check-fast` and
`check-openspec` beside those tagged `check-static`, for the projects a candidate affects, in
headwater's devenv shell on deneb, where the checks of the flake and the
root find Nix and the tools that only that shell gives. The person,
2026-12-18: "Agents shouldn't be running by hand. They need to be part
of the merge sluice gate and then they could run by hand using `sluice
exec`". No slow tier SHALL be in any gate.

#### Scenario: A failing test

- **WHEN** a test of a crate fails on a candidate
- **THEN** the gate of main or of a bolt refuses the candidate

#### Scenario: A spec that OpenSpec refuses

- **WHEN** a candidate's spec fails `openspec validate --strict`, or an open change of it would not archive
- **THEN** `root:openspec`, tagged `check-openspec`, fails with OpenSpec's words, and the gate of main or of a bolt refuses the candidate

### Requirement: devenv.nix asserts the version of bun and of Biome

`devenv.nix` SHALL assert on nixpkgs' package the version of bun that
`.prototools` pins, and the version of Biome that `devenv.nix` names
(`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: devenv.lock moves bun or Biome

- **WHEN** devenv.lock locks a nixpkgs whose bun or Biome is not the version pinned
- **THEN** the devenv shell fails to evaluate, in the change that moves it

### Requirement: .prototools alone pins bun and Rust

`.prototools` SHALL pin the one version of bun, so the pool's runner,
which proto sets up from `.prototools` alone, builds the site's archive
with the bun the shell's checks run, and timber's job applies the site
with it. It SHALL pin the one version of Rust, and `devenv.nix` SHALL
assert that `rust-toolchain.toml`'s channel is that version.

#### Scenario: A pin moves alone

- **WHEN** `.prototools` pins a bun other than nixpkgs' in `devenv.lock`, or a Rust other than `rust-toolchain.toml`'s channel
- **THEN** the devenv shell fails to evaluate
