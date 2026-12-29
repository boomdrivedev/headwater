# workflow-tools Specification

## Purpose
The tools that each job of headwater's GitHub workflows gets, and where
it gets them: each family tool by one step of its own action, Nix in no
job, and the checks that need Nix or the devenv shell on a host, in the
gate.

## Requirements

### Requirement: A family tool runs in a workflow only as one step of its own action

The job `timber` of `timber.yml` SHALL run timber by its one step. The
job `checks` of `sluice.yml` and the job `checks` of `sluice-pr.yml`
SHALL each run sluice by one step of `boomdrivedev/sluice-action`, and
the job `sign` of `sluice.yml` by its one step,
`boomdrivedev/sluice-action/sign`. No step of the workflows' own SHALL
install a family tool
(`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@75893d620782`).

#### Scenario: The checks jobs

- **WHEN** the jobs `timber` and `checks` are read
- **THEN** each runs its tool by one step of the tool's own action, sluice's as `boomdrivedev/sluice-action@b82aaa5baf80ff032b1fff0ff209e8b90b35089d`, and the other step of `sluice.yml`'s job `checks`, between its two `# sluice:` lines, is timber-action's push

### Requirement: sluice writes the pool's two workflows from headwater's settings

`sluice.yml` and `sluice-pr.yml` SHALL be what `sluice init actions`
writes from `.config/sluice.toml`, with timber-action's push step and
its `packages: write` kept. Each step of sluice's action SHALL name
v2.0.0 by the full hash that `action` of `[pools.forge]` gives.

#### Scenario: The workflows as sluice writes them

- **WHEN** `sluice init actions` runs over the tree without `--force`
- **THEN** it exits 0 and changes neither `sluice.yml` nor `sluice-pr.yml`

### Requirement: The job timber runs timber-action by its major version or a fix build's commit

The one step of the job `timber` of `timber.yml` SHALL be
`boomdrivedev/timber-action` named by its major version, `@v1`, or, in a
workflow that a stuck version stops, by the full hash of its fix build's
commit
(`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@c09b2145aeec`).

#### Scenario: The job timber

- **WHEN** the job `timber` is read
- **THEN** its one step is `boomdrivedev/timber-action` at `@v1`, or, while v1 is stuck, at the full hash of its fix build's commit

### Requirement: One job signs by sluice's action and holds no secret

The job `sign` of `sluice.yml` SHALL sign a dispatched run and a pull
request's head alike, by its one step, with the job's own identity. It
SHALL hold no secret and name no environment, and SHALL record nothing:
the host that leads the branch reads the signed result and records it
(`the-leading-host-records-a-pools-signed-result@493f8781b50e`).

#### Scenario: The job sign

- **WHEN** the job `sign` is read
- **THEN** its one step is `boomdrivedev/sluice-action/sign@b82aaa5baf80ff032b1fff0ff209e8b90b35089d`, and the job has no `environment` and no `secrets`

#### Scenario: The workflows as they land

- **WHEN** `grep -rnE 'curl|install-nix-action|TIMBER_REGISTRY' .github/workflows` runs
- **THEN** it finds the `registry` lines of timber-action's step in `timber.yml` and of its push step in `sluice.yml`, the one input timber-action's current major requires, and nothing else

### Requirement: No workflow installs Nix

No job of headwater's workflows SHALL install Nix, Cachix or devenv,
enter a shell that Nix builds, or run `nix`: no job builds a Nix
package or needs what `.prototools` cannot pin
(`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names@bfd2b9fe70dd`).
`root:release` SHALL fail naming each workflow with a line, outside a
comment, that installs Nix or takes a Nix cache.

#### Scenario: The workflows as they land

- **WHEN** each workflow under `.github/workflows` is read
- **THEN** no step installs Nix, Cachix or devenv, or runs `nix`, `nix-shell` or `devenv`

#### Scenario: A workflow that installs Nix

- **WHEN** `root:release-cases` gives a copy of the tree whose `sluice-pr.yml` holds a step of `cachix/install-nix-action`
- **THEN** `root:release` fails over it, naming `.github/workflows/sluice-pr.yml`

### Requirement: The pool builds each archive of the program on its own system

While the archives' tasks are on, main's gate and each bolt's SHALL
require `cli:dist-x86_64-linux`,
`cli:dist-aarch64-linux` and `cli:dist-aarch64-darwin`, on the pool
`forge` alone, whose setup is `proto`, on its systems `linux-x64`,
`linux-arm64` and `pool-macos-arm64`, GitHub's `macos-15`. deneb's signer
SHALL claim none of the three, so no archive is built on a computer of
the family's
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main@5ae057099787`).

#### Scenario: A candidate that changes the program

- **WHEN** the tasks are on, and sluice gates a candidate onto main or onto a bolt
- **THEN** each of the three tasks runs in a job of `sluice.yml` on its own system's runner, the job's push step puts the archive's cache entry in timber's store, and `macos-arm64` runs none of them

### Requirement: The archives' tasks are off until GitHub's jobs can start

`site:release` and the three `cli:dist-<system>` tasks are off since 28
December 2026: GitHub's jobs can't fetch moon's plugins at their old
address. Until a Sluice that gives the new address runs in those jobs,
no gate SHALL require them, and their systems, pool and signer SHALL stay
declared. They come back all together.

#### Scenario: The gates while the tasks are off

- **WHEN** the tasks are off, and sluice gates a candidate onto main or onto a bolt
- **THEN** the gate requires `check-static` and `check-openspec` alone, and no job of `sluice.yml` builds an archive

### Requirement: The flake's package builds by hand on a host

The task `nix:build` SHALL build the flake's package `.#default` and
fail where its `headwater --version` does not name the tree of the commit
that the checkout is at. It SHALL be in no layer, and no gate SHALL
require it: it runs by hand, on a host with Nix
(`nix-users-take-each-tool-from-the-boomdrive-flake`). It SHALL never
replay a cached run.

#### Scenario: A run by hand

- **WHEN** `nix:build` runs on a checkout with no uncommitted change
- **THEN** it builds the flake's package and passes where `headwater --version` names the tree of the checkout's commit

### Requirement: The gate runs the static checks and the specs' check on a host

Every branch's gate SHALL require the tasks tagged `check-static` and
`check-openspec`, for the projects a candidate affects, in headwater's
devenv shell on deneb, where the checks of the flake and the root find
Nix and the tools that only that shell gives. While nobody uses
headwater, no gate SHALL require `check-fast`: a merge checks format,
lint, types and specs, and the tests run by hand. No slow tier SHALL be
in any gate.

#### Scenario: A lint that fails

- **WHEN** a crate's lint fails on a candidate
- **THEN** the gate of main or of a bolt refuses the candidate

#### Scenario: A failing test

- **WHEN** a test of a crate fails on a candidate
- **THEN** no gate runs it, and `sluice exec main -- moon run ':#check-fast'` by hand fails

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

### Requirement: The tree pins the tools and the targets of the archives

`.prototools` SHALL pin the one version of zig and of cargo-zigbuild,
which build the archives on the pool and on a host alike.
`rust-toolchain.toml` SHALL list the Linux archives' targets,
`x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, since
proto's Rust plugin adds none
(`the-linux-archives-build-with-zig-from-the-trees-pins@321fa2f62e9e`).

#### Scenario: The pool builds a Linux archive

- **WHEN** a runner that proto alone set up runs `cli:dist-x86_64-linux`
- **THEN** `dist.sh` finds the zig and the cargo-zigbuild that `.prototools` lists, and rustup installs the target
