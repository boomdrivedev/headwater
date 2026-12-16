# Tasks

One agent works these tasks in order, after it reads this change: its
proposal, its design and its specs. The design's decision numbers are in
brackets. Run each command from the root of the place, as it is written.
A comment in a workflow or in a `moon.yml` says its point. It names a
rule only as a claim in Boom, by the claim's name
(`a-code-comment-says-its-point-or-names-a-claim`). No task changes a
crate, a task's command, `.prototools` or `devenv.nix`. No moon task can
run a workflow, because only GitHub's runners run one. So the check of
each workflow task is treefmt over the file, which is `root:format`'s
formatter for that file alone, and a read of its steps. No task reads a
Markdown file for its words (record 0001): a record and `CLAUDE.md` are
read by hand.

## 1. The job fast gets its tools without Nix

- [ ] 1.1 Rewrite the job `fast` of `.github/workflows/ci.yml` as design
  decisions 1 and 2 give it. Keep the matrix of `ubuntu-latest` and
  `macos-latest`, the checkout with `fetch-depth: 0`, the step
  `git branch main origin/main` on a pull request, and the
  `actions/cache@v4` step. Remove the steps that install Nix and Cachix
  and add devenv. Add, in this order: `rustup toolchain install`;
  `moonrepo/setup-toolchain@v0` with `auto-install: true`;
  `oven-sh/setup-bun@v2` with `bun-version: 1.4.2`; and
  `biomejs/setup-biome@v2` with `version: 2.5.13`. The cache step comes
  after them. The last step runs
  `moon run ':#check-fast' --query 'project=[core,lookups,store,cli,plugin-boomdrive,site]'`.
  Give each setup step a comment that says what it installs and from
  where. The comments of the bun and Biome steps say that each version
  is the devenv shell's version. The comment of the run step says why
  `nix` and `root` are not in the list (decisions 1 and 3), and that a
  new project whose checks need no Nix goes into the list [1, 2].
  Check: `devenv shell -- treefmt --ci .github/workflows/ci.yml` exits
  0, and
  `sed -n '/^  fast:/,/^  conventional:/p' .github/workflows/ci.yml | grep -v '^ *#' | grep -c -E 'nix|cachix|devenv'`
  prints `0`. Each `with:` key is an input that the action declares:
  `gh api repos/moonrepo/setup-toolchain/contents/action.yml -H 'Accept: application/vnd.github.raw'`,
  `gh api repos/oven-sh/setup-bun/contents/action.yml -H 'Accept: application/vnd.github.raw'`
  and
  `gh api repos/biomejs/setup-biome/contents/action.yaml -H 'Accept: application/vnd.github.raw'`
  each list the inputs that the step uses. And
  `devenv shell -- moon query tasks 'taskTag=check-fast && project=[core,lookups,store,cli,plugin-boomdrive,site]'`
  lists the `check-fast` tasks of those six projects and no task of
  `nix` or `root`.
- [ ] 1.2 Edit the head comment of `site/moon.yml`. On a host, bun and
  Biome come from the devenv shell. In CI's job `fast`, they come from
  their own actions at the same versions. Edit the head comment of
  `nix/moon.yml`. Its lint and type check run on a host alone, at the
  gate and by hand, because no CI job installs Nix except the build of
  the flake's package
  (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`)
  [2, 3]. Check:
  `devenv shell -- treefmt --ci site/moon.yml nix/moon.yml` exits 0,
  and `devenv shell -- moon query tasks 'project=[nix,site]'` lists
  `nix:lint`, `nix:typecheck` and the site's tasks.

## 2. The job conventional runs convco's own release

- [ ] 2.1 Rewrite the job `conventional` of `.github/workflows/ci.yml`
  as design decision 4 gives it. Keep the checkout with
  `fetch-depth: 0`. Remove the step that installs Nix. One step
  downloads
  `https://github.com/convco/convco/releases/download/v0.7.2/convco-v0.7.2-x86_64-unknown-linux-musl.tar.gz`
  with `curl -fsSL`, checks it with `sha256sum -c` against
  `a34797bb6867d3444cce9466c96d49abea4cecd02cac12dce218b637570fd0d4`,
  and unpacks it into `$RUNNER_TEMP`. The next step finds the newest
  `v*` tag as before, and runs
  `"$RUNNER_TEMP/convco-v0.7.2-x86_64-unknown-linux-musl/convco" check ${last:+"$last..HEAD"}`.
  The comments say three things: 0.7.2 is the convco that the job ran
  from the nixpkgs of `flake.lock`; the workflow writes the digest
  because the release's own `.sha256` file comes from the same place as
  the archive; and the job installs no Nix [4]. Check:
  `devenv shell -- treefmt --ci .github/workflows/ci.yml` exits 0;
  `sed -n '/^  conventional:/,$p' .github/workflows/ci.yml | grep -v '^ *#' | grep -c -E 'nix|cachix|devenv'`
  prints `0`; and
  `curl -fsSL https://github.com/convco/convco/releases/download/v0.7.2/convco-v0.7.2-x86_64-unknown-linux-musl.tar.gz | shasum -a 256`
  prints the digest that the workflow writes.

## 3. The build, the pages and the record

- [ ] 3.1 Edit the head comment of `.github/workflows/ci.yml`. The
  flake builds on macOS and on Linux in the job `build`, the one job of
  headwater's workflows that installs Nix. The job `fast` runs the fast
  checks of the crates, the plugin and the site, with each tool from
  that tool's own setup. The job `conventional` runs convco's own
  release. Edit the job `build`'s comment so that it says why it
  installs Nix: it builds the flake's package, a Nix package
  (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).
  Its steps stay as they are [5]. Check:
  `devenv shell -- treefmt --ci .github/workflows/ci.yml` exits 0, and
  `grep -c 'install-nix-action' .github/workflows/ci.yml` prints `1`.
- [ ] 3.2 Edit the comment above the bun step of
  `.github/workflows/pages.yml`. bun's own action gives the build the
  bun of the devenv shell, so the build installs no Nix
  (`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`).
  Its steps stay as they are [6]. Check:
  `devenv shell -- treefmt --ci .github/workflows/pages.yml` exits 0,
  and
  `grep -v '^ *#' .github/workflows/pages.yml | grep -c -E 'nix|devenv'`
  prints `0`.
- [ ] 3.3 Edit `CLAUDE.md`. In its "Releases" section, the sentence
  about `.github/workflows/ci.yml` says four things: CI builds the
  flake in the one job that installs Nix; it runs the fast checks of
  the crates, the plugin and the site with tools that it gets without
  Nix; it checks the commits with convco's own release; and it releases
  nothing. In its "Checks" section, add after the table: CI's job
  `fast` runs the `check-fast` tasks of those six projects, and the
  fast checks of the flake and the root run only in the devenv shell on
  a host [1, 3]. Check: `git grep -n 'installs Nix' -- CLAUDE.md`
  prints a line of each section, and you read both sections by hand.
- [ ] 3.4 Write
  `docs/adr/0022-headwaters-checks-outside-the-gate-get-their-tools-without-nix.md`,
  a MADR record in the form of record 0019: `number: 22`, the title
  "headwater's checks outside the gate get their tools without Nix",
  `status: proposed`, the date, and as decision-makers this change's
  design and its code stage. Its context quotes the rule
  `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`
  and the user's words in it. Its outcome is design decisions 1 to 6,
  each with the paths not taken. It says that the rule is the user's,
  and that decisions 1 to 6 are the design's own. Propose the record to
  Boom as the decision
  `headwaters-checks-outside-the-gate-get-their-tools-without-nix`,
  binding headwater, resting on
  `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`,
  with this change's design as its provenance, as the
  `boom:proposing-claims` skill says [7]. Check:
  `head -4 docs/adr/0022-*.md` shows `number: 22`, the title and
  `status: proposed`;
  `boom show headwaters-checks-outside-the-gate-get-their-tools-without-nix`
  shows it as proposed; and you read the record by hand.

## Workflow follow-up

- The jobs first run on GitHub's runners at the bolt's pull request. A
  failure there sends the change back.
- After the verify stage, the change is archived. The archive writes
  `openspec/specs/workflow-tools/spec.md` and the changed scenario of
  `openspec/specs/versioning/spec.md`.
