# Verify

The change holds, and it is ready to archive. This report covers the
branch `change/headwaters-pages-and-checks-get-their-tools-without-nix`
at `ffeb6e1`, against the bolt
`bolt/headwaters-checks-outside-the-gate-run-without-nix` at `8a5171d`.

## The gate's checks

`sluice exec bolt/headwaters-checks-outside-the-gate-run-without-nix` ran
once and passed: 6 tasks, 3 of them replayed from the cache.

| task | outcome |
|---|---|
| `nix:lint` | passed (cached) |
| `nix:typecheck` | passed (cached): `flake.nix` parses, and `flake.lock` locks its inputs |
| `site:format` | passed: Biome checked 12 files and applied no fixes |
| `site:lint` | passed: Biome checked 15 files and applied no fixes |
| `site:typecheck` | passed (cached): astro check found 0 errors, 0 warnings and 0 hints |
| `root:format` | passed: treefmt formatted 154 files and changed 0 |

sluice recorded the results under their keys for `ffeb6e1`.

## OpenSpec

- `openspec instructions apply --change headwaters-pages-and-checks-get-their-tools-without-nix --json`
  reports `state: all_done`. All 7 tracked tasks (1.1, 1.2, 2.1, 3.1,
  3.2, 3.3 and 3.4) are done.
- `openspec validate headwaters-pages-and-checks-get-their-tools-without-nix --strict`
  reports that the change is valid.

## Requirements and scenarios

### workflow-tools: Only the build of the flake's package installs Nix

- *The workflows as they land.* Met. Of `ci.yml`, `pages.yml` and
  `publish.yml`, the only lines outside comments that name Nix, Cachix
  or devenv are `cachix/install-nix-action@v31` and `nix build` in the
  job `build` of `ci.yml`. `grep -c 'install-nix-action'` on `ci.yml`
  prints `1`. The jobs `fast` and `conventional` and `pages.yml` each
  print `0` for `nix|cachix|devenv` outside comments. The action that
  `publish.yml` uses, `boomdrivedev/timber-action`, names no Nix, Cachix
  or devenv in its `action.yml`.
- *The build of the flake's package.* Met. The job `build` runs on
  `ubuntu-latest` and on `macos-latest`. It installs Nix and runs
  `nix build .#default`. It exits 1 if `headwater --version` does not
  name `git rev-parse HEAD`. Its comment names the rule.

### workflow-tools: The job fast runs the fast checks of the crates, the plugin and the site

- *A pull request.* Met by the workflow as written. The matrix is
  `ubuntu-latest` and `macos-latest`, and the job runs
  `moon run ':#check-fast' --query 'project=[core,lookups,store,cli,plugin-boomdrive,site]'`.
  `moon query tasks` with that filter lists the `check-fast` tasks of the
  six projects, `store:schema-generated` and `site:build` among them, and
  no task of `nix` or `root`. Without the project filter, the query
  lists the tasks of `nix` and `root` as well. A run of
  `moon run ':#check-fast' --query 'project=[nix]'` ran `nix:lint` and
  `nix:typecheck` and no other task, so `--query` filters the targets of
  `moon run` in moon 2.6.1.
- *A failing test.* Met by the workflow as written. The job runs each
  crate's `test` under `fail-fast: false`. A failed task fails `moon run`
  and the job on that platform only.

The runtime of both scenarios shows first on GitHub's runners, when the
bolt's pull request runs CI. No host runs a workflow, and the design
accepts this risk.

### workflow-tools: The job fast gets each tool without Nix

- *The job's steps.* Met. The steps are, in this order:
  `rustup toolchain install`, `moonrepo/setup-toolchain@v0` with
  `auto-install: true`, `oven-sh/setup-bun@v2` with `bun-version: 1.4.2`,
  `biomejs/setup-biome@v2` with `version: 2.5.13`, `actions/cache@v4`,
  and then the `moon run`. Each `with:` key is an input that the
  action's own `action.yml` (or `action.yaml`) declares. No step
  installs Nix, Cachix or devenv. Each setup step has a comment that
  says what it installs and from where.
- *The versions that the tasks run.* Met.
  - proto: `.moon/toolchains.yml` names 0.63.1, and
    `moonrepo/setup-toolchain`'s `getProtoVersion` reads `proto.version`
    from `.moon/toolchains.*`.
  - moon and Rust: `.prototools` pins moon 2.6.1 and Rust 1.99.1, and
    `rust-toolchain.toml` names channel 1.99.1 with clippy and rustfmt.
  - bun and Biome: the devenv shell reports bun 1.4.2 and Biome 2.5.13,
    the versions that the workflow writes.

### workflow-tools: The job conventional runs convco's own release

- *The commits of a pull request.* Met. The job downloads
  `convco-v0.7.2-x86_64-unknown-linux-musl.tar.gz` from convco's release
  `v0.7.2`. The archive at that URL has the SHA-256 digest
  `a34797bb6867d3444cce9466c96d49abea4cecd02cac12dce218b637570fd0d4`,
  which the workflow writes. The archive holds
  `convco-v0.7.2-x86_64-unknown-linux-musl/convco`, which the next step
  runs as `convco check ${last:+"$last..HEAD"}` over the newest `v*`
  tag.
- *An archive with another digest.* Met. `sha256sum -c` exits non-zero
  on a mismatch. The step stops before `tar`, and the step that runs
  convco never starts.
- *A commit that is not conventional.* Met. `convco check` reads
  `.versionrc` and fails on, and names, a commit that does not conform.
  This is the same convco 0.7.2 that the job ran before from the
  nixpkgs of `flake.lock`.

### workflow-tools: The pages build gets bun from bun's own action

- *A push to main that touches the site.* Met. The job `build` takes bun
  1.4.2 by `oven-sh/setup-bun@v2`, runs `bun install --frozen-lockfile`
  and `bun run build` in `site`, and uploads `site/dist`. Outside
  comments, `pages.yml` names neither Nix nor devenv. The comment above
  the bun step names the rule.

### versioning: The tree makes no version, no tag and no release

- *A push to main.* Met. `ci.yml` builds the flake on each platform, runs
  the fast checks of the crates, the plugin and the site on each
  platform, and runs convco over the commits since the newest `v*` tag.
  Its permission is `contents: read`, and no step commits, tags or
  makes a release.
- *The notes' template.* No file that this scenario covers changed. The
  delta carries the scenario unchanged from the baseline spec.

## Records and documentation

- `site/moon.yml` and `nix/moon.yml`: the head comments say where each
  project's tools come from on a host and in CI (task 1.2).
- `CLAUDE.md`: the "Checks" section, after its table, names the six
  projects of the job `fast` and says that the flake's and the root's
  fast checks run only in the devenv shell. The "Releases" section says
  that CI builds the flake in its one job that installs Nix, runs the
  fast checks without Nix, checks the commits with convco's own release,
  and releases nothing (task 3.3).
- `docs/adr/0022-headwaters-checks-outside-the-gate-get-their-tools-without-nix.md`
  has `number: 22`, its title and `status: proposed`. It quotes the rule
  and the user's words, and records D1 to D6 with the options not taken
  (task 3.4).
- In Boom, `boom show headwaters-checks-outside-the-gate-get-their-tools-without-nix`
  shows the decision as proposed. It binds headwater, rests on
  `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`,
  and gives this change's design as its origin.

## Open on the person

Record 0022 and the Boom decision stay proposed until the user accepts
them. The rule that they rest on is the user's, and decisions D1 to D6
are the design's own.
