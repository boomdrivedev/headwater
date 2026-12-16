---
number: 22
title: headwater's checks outside the gate get their tools without Nix
status: proposed
date: 2026-12-16
decision-makers:
- the change headwaters-pages-and-checks-get-their-tools-without-nix's design
- its code stage, which wrote it into `.github/workflows/ci.yml`, `.github/workflows/pages.yml`, `site/moon.yml`, `nix/moon.yml` and `CLAUDE.md`
---

# headwater's checks outside the gate get their tools without Nix

Status: proposed, until the user has seen it as a record. That Nix is
installed on a GitHub-hosted runner only in a job that builds Nix
packages is the user's rule. Decisions D1 to D6 are the change's
design's own, made on the rules written, so cheap to change. It is
proposed to Boom as the decision
`headwaters-checks-outside-the-gate-get-their-tools-without-nix`.

## Context and problem statement

Two jobs of headwater's CI installed Nix and built no Nix package. The
job `fast` installed Nix, Cachix and devenv, and ran the whole fast
layer in the devenv shell. The job `conventional` installed Nix to run
convco by `nix shell`. The job `build` installs Nix and builds the
flake's package. `pages.yml` already took bun by `oven-sh/setup-bun`
and installed no Nix.

The rule
`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`
says: "Nix is installed on a GitHub-hosted runner only in a job that
builds Nix packages." A checks, pages, publish or apply job that
installs Nix, or enters a shell that Nix builds, breaks it. The user,
on 2026-12-15, of the Nix install in sluice's pool workflow: "We said
we want an actual GitHub action and we don't want fucking Nix installs
like this." From the researcher's options, the user chose Nix only in a
job that builds Nix packages.

The `check-fast` tasks of the four crates, the plugin and the site need
cargo, rustfmt, clippy, libclang, git, Biome and bun. The tasks of
`nix` run statix and `nix-instantiate`. The tasks of `root` run treefmt
with treefmt-nix's formatters, cargo-deny and `nix eval`. The gate runs
`#check-static` alone, on a host (record 0004), and CI's results gate
nothing.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The job `fast` runs the fast checks of the crates, the plugin and the site

The job runs
`moon run ':#check-fast' --query 'project=[core,lookups,store,cli,plugin-boomdrive,site]'`.
These six projects need no Nix. In moon 2.6.1, a list of projects in
`--query` filters the targets of `moon run`, and `project!=` does not.
So the job names its projects, and a project added to
`.moon/workspace.yml` whose checks need no Nix goes into the list.

- Not taken: the whole fast layer without Nix. `nix:typecheck` runs
  `nix-instantiate`, `root:release` reads TOML by `nix eval`, and
  `root:format` runs treefmt with formatters from treefmt-nix.
- Not taken: the checks that need Nix in the job `build`. That job
  would then be a checks job that installs Nix, which the rule forbids.
- Not taken: a new tag for CI's tasks. Each tag of the workspace is a
  layer, and a tag that names what CI runs is not a layer.

### D2. The job `fast` gets each tool from that tool's own setup

On `ubuntu-latest` and on `macos-latest`, the job runs
`rustup toolchain install` for `rust-toolchain.toml`.
`moonrepo/setup-toolchain@v0` with `auto-install: true` installs proto
at the version of `.moon/toolchains.yml`, and then the pins of
`.prototools`, moon and Rust. `oven-sh/setup-bun@v2` installs bun 1.4.2,
and `biomejs/setup-biome@v2` installs Biome 2.5.13, the versions of the
devenv shell. `actions/cache@v4` keeps the cargo build. libclang and git
come from the runner's image.

- Not taken: proto from its release by a step that checks the digest.
  That writes `devenv.nix`'s four digests into the workflow a second
  time.
- Not taken: `dtolnay/rust-toolchain` or a similar action. That is a
  second pin of Rust beside `rust-toolchain.toml` and `.prototools`.
- Not taken: bun pinned in `.prototools`. That changes the bun of every
  host, which the gate runs in `site:typecheck`.
- Not taken: Biome from `site/package.json`. That changes the Biome of
  every host, which treefmt and the gate run.

### D3. The flake's and the root's fast checks stay with the devenv shell

No CI job runs `nix:lint`, `nix:typecheck`, `root:format`,
`root:licenses`, `root:toolchain`, `root:release` or
`root:release-cases`. The gate runs the four that are `check-static` on
a host at every landing. An agent or a person runs the other three by
hand, in the fast layer.

- Not taken: cargo-deny from its release, so that `root:licenses` and
  `root:toolchain` run in CI. The gate already runs `root:licenses`, and
  `root:toolchain` checks a host's tools
  (`tools-at-their-pinned-versions@274efe1244ff`), and a runner is not a
  host that runs the gate.

### D4. The job `conventional` runs convco's own release, checked by its digest

The job downloads `convco-v0.7.2-x86_64-unknown-linux-musl.tar.gz` from
convco's release `v0.7.2`, checks it with `sha256sum -c` against
`a34797bb6867d3444cce9466c96d49abea4cecd02cac12dce218b637570fd0d4`,
which the workflow writes, and unpacks it into `$RUNNER_TEMP`. It runs
that convco over the commits since the newest `v*` tag. convco 0.7.2 is
the convco that the job ran from the nixpkgs of `flake.lock`, so its
verdicts do not change.

- Not taken: the digest from the release's own `.sha256` file. That
  file comes from the same place as the archive, so it proves nothing
  against a changed release.
- Not taken: `cargo install convco`. That builds convco at each run, for
  minutes.
- Not taken: convco 0.6.3, the version of the commit-msg hook in the
  devenv shell. With it, the job runs another convco, and its verdicts
  can change.

### D5. The job `build` keeps Nix

The job `build` builds the flake's package, a Nix package, so it keeps
`cachix/install-nix-action@v31` and its steps. It is the one job of
headwater's workflows that installs Nix, and its comment names the rule.

- Not taken: the build's move into the family flake's cache job in
  boomdrive. headwater's job builds a Nix package, and the rule allows
  that.

### D6. `pages.yml` keeps its steps and says why it has no Nix

The comment above the bun step says that bun's own action gives the
build the bun of the devenv shell, so the build installs no Nix, and
names the rule.

- Not taken: a change to the pages build's steps. It installs no Nix
  already.

### Consequences

- Good: only the job `build` of headwater's workflows installs Nix, and
  the job `fast` still runs each crate's tests on Linux and on macOS.
- Good: the job `fast` runs the versions of proto, moon and Rust that
  the tree pins, and the workflow writes none of them.
- Bad: no CI job runs the fast checks of `nix` and `root`. A fault of
  `root:release`, `root:release-cases` or `root:toolchain` shows only
  when someone runs it on a host.
- Bad: the workflows name bun 1.4.2 and Biome 2.5.13 a second time, and
  no check holds them to the devenv shell's versions.
- Bad: bindgen in the job `fast` takes the runner's libclang, which no
  file of the tree pins.
