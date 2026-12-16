# Design

## Context

See proposal.md for why. `.github/workflows/ci.yml` has three jobs:

- `build` installs Nix by `cachix/install-nix-action@v31`, builds
  `.#default` on `ubuntu-latest` and on `macos-latest`, and checks the
  line that `headwater --version` prints.
- `fast` installs Nix and Cachix, adds devenv by `nix profile add`, and
  runs `devenv shell -- moon run ':#check-fast'` on both platforms.
- `conventional` installs Nix and runs
  `nix shell --inputs-from . nixpkgs#convco -c convco check`, which is
  convco 0.7.2 from the nixpkgs of `flake.lock`.

`.github/workflows/pages.yml` installs no Nix. It takes bun 1.4.2 by
`oven-sh/setup-bun@v2` and builds the site.

The devenv shell gives each check its tools on a host. `.prototools`
pins moon 2.6.1 and Rust 1.99.1, `.moon/toolchains.yml` names proto
0.63.1, and `rust-toolchain.toml` names Rust 1.99.1 with clippy and
rustfmt. `devenv.nix` gives bun 1.4.2, Biome 2.5.13, statix, nix,
cargo-deny 0.20.2, treefmt and its formatters, jq, and the libclang that
bindgen uses.

The `check-fast` tasks need these tools:

| project | tasks | tools |
|---|---|---|
| `core`, `lookups`, `store`, `cli`, `plugin-boomdrive` | format, lint, typecheck, test, and `store:schema-generated` | cargo, rustfmt, clippy; libclang for bindgen; git for some tests |
| `site` | format, lint, typecheck, build, and `install` before them | Biome; bun |
| `nix` | lint, typecheck | statix; `nix-instantiate` |
| `root` | format, licenses, toolchain, release, release-cases | treefmt with treefmt-nix's formatters; cargo-deny; `nix eval` |

The gate runs `#check-static` alone, on a host (record 0004). CI's
results gate nothing. The jobs are the only place that runs headwater's
tests on Linux.

## Goals / Non-Goals

**Goals:**

- Each job of `ci.yml` except `build`, and each job of `pages.yml`, gets
  its tools without Nix.
- The tests of each crate still run on Linux and on macOS at each pull
  request and each push to main.
- The tools that the job `fast` runs are the versions that a host runs.

**Non-Goals:**

- A change to a task, to `.prototools` or to `devenv.nix`.
- A check of the workflows' YAML, or of their pins against the devenv
  shell.

## Decisions

### D1. The job `fast` runs the fast checks of the crates, the plugin and the site

The job runs:

```sh
moon run ':#check-fast' --query 'project=[core,lookups,store,cli,plugin-boomdrive,site]'
```

These six projects need no Nix (Context). In moon 2.6.1, a positive
list of projects in `--query` filters the targets of `moon run`: with
`project=[nix,store]`, moon ran the tasks of `nix` and `store` and no
others. `project!=` does not filter them. With `project!=nix && …` moon
ran every crate's tasks too, and `taskToolchain=rust` takes `root`'s
tasks. So the job names its projects. A change that adds a project to
`.moon/workspace.yml` adds the project to this list when the project's
checks need no Nix.

- Not taken: the whole fast layer without Nix. `nix:typecheck` runs
  `nix-instantiate`, `root:release` reads TOML by `nix eval`, and
  `root:format` runs treefmt with formatters from treefmt-nix. Without
  Nix, none of these runs.
- Not taken: the checks that need Nix in the job `build`, which installs
  Nix. That job would then be a checks job that installs Nix, which the
  rule forbids.
- Not taken: a new tag for CI's tasks. Each tag of the workspace is a
  layer, and a tag that names what CI runs is not a layer.

### D2. The job `fast` gets each tool from that tool's own setup

The steps, in order, on `ubuntu-latest` and on `macos-latest`:

1. `actions/checkout@v5` with `fetch-depth: 0`, and on a pull request
   `git branch main origin/main`, as before.
2. `rustup toolchain install`, by the runner's rustup. It reads
   `rust-toolchain.toml` and installs 1.99.1 with the `minimal` profile,
   clippy and rustfmt. `devenv.nix`'s `headwater:proto:install` runs it
   before proto for this reason: proto's Rust plugin otherwise finds the
   toolchain listed but empty, and installs nothing.
3. `moonrepo/setup-toolchain@v0` with `auto-install: true`. The action
   reads proto's version, 0.63.1, from `.moon/toolchains.yml` and
   installs proto. Then it runs `proto install`, which installs the
   pins of `.prototools`: moon 2.6.1 and Rust 1.99.1. `.prototools`
   pins moon, so the action installs no moon of its own. The action
   caches `~/.proto` by `.prototools` and `.moon/toolchains.yml`. The
   workflow writes no version of proto, moon or Rust.
4. `oven-sh/setup-bun@v2` with `bun-version: 1.4.2`, as `pages.yml`
   has it.
5. `biomejs/setup-biome@v2` with `version: 2.5.13`. The action checks
   the download's digest by default.
6. `actions/cache@v4` over `target`, `~/.cargo/registry` and
   `~/.cargo/git`, keyed by `Cargo.lock` and `.prototools`, as before.
7. The `moon run` of D1.

libclang for bindgen and git come from the runner's image: Ubuntu's
LLVM packages, and macOS's Xcode.

- Not taken: proto from its release by a step of the workflow that
  checks the digest. That writes `devenv.nix`'s four digests into the
  workflow a second time.
- Not taken: `dtolnay/rust-toolchain` or a similar action. That is a
  second pin of Rust beside `rust-toolchain.toml` and `.prototools`.
- Not taken: bun pinned in `.prototools`. That changes the bun of every
  host, which the gate runs in `site:typecheck`, and this change
  changes no host's tools.
- Not taken: Biome from `site/package.json`. That changes the Biome of
  every host, which treefmt and the gate run.

### D3. The flake's and the root's fast checks stay with the devenv shell

No CI job runs `nix:lint`, `nix:typecheck`, `root:format`,
`root:licenses`, `root:toolchain`, `root:release` or
`root:release-cases`. Each needs Nix, or a tool that only the devenv
shell gives (Context). The gate runs `nix:lint`, `nix:typecheck`,
`root:format` and `root:licenses` on a host at every landing, because
they are `check-static`. An agent or a person runs the other three by
hand, in the fast layer.

- Not taken: cargo-deny from its release, so that `root:licenses` and
  `root:toolchain` run in CI. The gate already runs `root:licenses`.
  `root:toolchain` checks a host's tools
  (`tools-at-their-pinned-versions@274efe1244ff`), and a runner is not a
  host that runs the gate.

### D4. The job `conventional` downloads convco's release and checks its digest

The job downloads
`https://github.com/convco/convco/releases/download/v0.7.2/convco-v0.7.2-x86_64-unknown-linux-musl.tar.gz`
and checks it with `sha256sum -c` against
`a34797bb6867d3444cce9466c96d49abea4cecd02cac12dce218b637570fd0d4`,
which the workflow writes. It unpacks the archive into `$RUNNER_TEMP`.
The archive holds `convco-v0.7.2-x86_64-unknown-linux-musl/convco`.
Then the job runs that binary as
`convco check ${last:+"$last..HEAD"}` over the newest `v*` tag, as
before. The job runs convco 0.7.2 today, so its verdicts do not change.

- Not taken: the digest from the release's own `.sha256` file. That
  file comes from the same place as the archive, so it proves nothing
  against a changed release.
- Not taken: `cargo install convco`. That builds convco at each run,
  for minutes.
- Not taken: convco 0.6.3, the version of the commit-msg hook in the
  devenv shell. With it, the job would run another version of convco
  and its verdicts could change.

### D5. The job `build` keeps Nix

The job `build` builds the flake's package, a Nix package, so it keeps
`cachix/install-nix-action@v31` and its steps. Its comment says that it
is the one job of headwater's workflows that installs Nix, and why, by
the claim's name.

- Not taken: the move into the family flake's cache job in boomdrive.
  The proposal puts it out of scope.

### D6. `pages.yml` keeps its steps and says why it has no Nix

The comment above the bun step says that bun's own action gives the
build the bun of the devenv shell, so the build installs no Nix, and
names `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`.

### D7. Record 0022 and the decision in Boom

`docs/adr/0022-headwaters-checks-outside-the-gate-get-their-tools-without-nix.md`
records D1 to D6 with the paths not taken. Boom gets the record as the
decision `headwaters-checks-outside-the-gate-get-their-tools-without-nix`.
It binds headwater, rests on
`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`,
and names this change's design as its provenance. The rule is the
user's. D1 to D6 are this design's own choices, made on the written
rules, and are cheap to change.

## Risks / Trade-offs

- [A job's steps run first on GitHub's runners, at the bolt's pull
  request. No host runs a workflow.] → The apply stage checks each step
  against the inputs of its action, as D2 names them. A failure at the
  bolt's pull request sends the change back.
- [bindgen on a runner uses the image's libclang, which no file of the
  tree pins.] → It does so only in CI. `tools-at-their-pinned-versions`
  binds the hosts that run the gate. If a runner's image has no
  libclang, the job fails at its first build of the store crate, and
  that failure names the cause.
- [The bun and Biome versions in the workflows can drift from the
  versions of the devenv shell when `devenv.lock` moves nixpkgs.] → The
  comment at each version says that it is the devenv shell's version. A
  change that moves `devenv.lock` moves these versions too. A check of
  them is out of scope.
- [`moonrepo/setup-toolchain` runs proto's installer script from moon's
  default branch.] → The job builds nothing that ships, and its token
  only reads the repository's contents.
- [`root:release`, `root:release-cases` and `root:toolchain` no longer
  run outside a host.] → An agent or a person runs them by hand in the
  fast layer. The results of CI's jobs gate nothing (record 0004).

## Migration Plan

Nothing migrates. To roll back, revert the commits of `ci.yml` and
`pages.yml`.
