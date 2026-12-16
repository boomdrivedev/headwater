# Proposal

## Why

Two jobs of headwater's CI install Nix and build no Nix package. The job
`fast` installs Nix and devenv to run the fast layer in the devenv shell,
and the job `conventional` installs Nix to run convco by `nix shell`.
Nix is installed on a GitHub-hosted runner only in a job that builds
Nix packages
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`),
so each of these jobs gets its tools without Nix. headwater's pages
build already installs no Nix: `pages.yml` takes bun by
`oven-sh/setup-bun`.

## What Changes

- The job `fast` of `.github/workflows/ci.yml` installs no Nix, no
  devenv and no Cachix. On Linux and on macOS, rustup installs the
  toolchain that `rust-toolchain.toml` names, proto's setup installs
  proto at the version that `.moon/toolchains.yml` names and then the
  pins of `.prototools` (moon and Rust), bun's own action installs bun
  1.4.2, and Biome's own action installs Biome 2.5.13, the versions that
  the devenv shell holds. The job runs the `check-fast` tasks of the four
  crates, the plugin and the site.
- The fast checks of the flake and of the root leave CI: `nix:lint`,
  `nix:typecheck`, `root:format`, `root:licenses`, `root:toolchain`,
  `root:release` and `root:release-cases`. Each needs Nix, or a tool
  that only the devenv shell gives. The gate runs the ones that are
  `check-static` on a host, and an agent or a person runs the others by
  hand in the devenv shell.
- The job `conventional` runs convco 0.7.2 from convco's own release for
  Linux. The job checks the archive against its SHA-256 digest, which
  the workflow writes. It installs no Nix.
- The job `build` keeps Nix, because it builds the flake's package, a
  Nix package. It is the one job of headwater's workflows that installs
  Nix.
- `.github/workflows/pages.yml` runs the same steps as before. Its
  comment says that bun's own action gives the build its bun, so the
  build installs no Nix.
- `CLAUDE.md`, `site/moon.yml` and `nix/moon.yml` say where each check
  gets its tools in CI. Record 0022 holds the decisions, and Boom gets
  it as a proposed decision.

Out of scope:

- Moving the build of the flake's package into the family flake's cache
  job in boomdrive, as the research's table of workflows says. headwater's
  job `build` builds a Nix package, and the rule allows that. If the
  plan wants the move, it orders a later change in boomdrive and in
  headwater.
- Reading `root:release`'s TOML without Nix, so that `root:release` and
  `root:release-cases` can run in CI. That waits on a later change, if
  the plan wants one.
- A check that holds the bun and Biome versions in the workflows to the
  devenv shell's versions. That waits on a later change, if the plan
  wants one.
- A sluice pool for headwater, and sluice's own action. headwater has no
  pool.
- The hosts' tools. The devenv shell, the gate and `.prototools` stay as
  they are.

## Capabilities

### New Capabilities

- `workflow-tools`: the tools that each job of headwater's GitHub
  workflows gets, and where it gets them. Nix is only in the job that
  builds the flake's package. Every other job gets its tools from their
  own actions and releases.

### Modified Capabilities

- `versioning`: the scenario "A push to main" of the requirement "The
  tree makes no version, no tag and no release" says that `ci.yml` runs
  the fast checks of the crates, the plugin and the site, not the whole
  fast layer.

## Impact

- `.github/workflows/ci.yml`: the jobs `fast` and `conventional` change,
  and comments change in the job `build` and at the head of the file.
- `.github/workflows/pages.yml`: a comment changes.
- `CLAUDE.md`, `site/moon.yml` and `nix/moon.yml`: comments and text
  change.
- `docs/adr/0022-headwaters-checks-outside-the-gate-get-their-tools-without-nix.md`
  is a new file, and Boom gets the decision of the same name.
- No crate, no task's command, no gate and no host's tool changes.
  headwater's binary does not change.
