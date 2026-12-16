# Proposal

## Why

Two files of headwater pin each of three tools, and no check holds
them equal (`tools-at-their-pinned-versions@274efe1244ff`). CI's job
`conventional` checks the commits with convco 0.7.2 from convco's
release, while the commit-msg hook checks each message with the devenv
shell's convco 0.6.3, so two convcos give the verdicts. The workflows
name bun 1.4.2 and Biome 2.5.13 for their setup actions, and devenv.nix
takes `pkgs.bun` and `pkgs.biome` and names no version, so a move of
devenv.lock changes the shell's bun or Biome and leaves the workflows'.
boomdrive-design ruled on batch 257: one convco checks every commit, and
a check that the gate runs holds the workflows' bun and Biome to the
tree's pin.

## What Changes

- `devenv.nix` names convco 0.6.3, bun 1.4.2 and Biome 2.5.13, and
  asserts each on nixpkgs' package, as it asserts cargo-deny's. The
  commit-msg hook runs that convco, and the shell puts it on `PATH`.
  The shell's bun and Biome are the asserted packages.
- A new task `root:commits`, tagged `check-static` and `check-fast`,
  runs `check-commits.sh`: the hook's convco, with the hook's
  `--config .versionrc` and no other flag, over the commits since the
  newest `v<major>.<minor>.<patch>` tag, as boomdrive's `root:commits`
  does. Every branch's gate runs it, so no commit reaches a bolt or
  `main` that the hook's convco refuses.
- A new task `root:workflow-tools`, tagged `check-static` and
  `check-fast`, runs `check-workflow-tools.sh`: it reads each workflow
  under `.github/workflows` and `devenv.nix`, and fails where a step of
  `oven-sh/setup-bun` names a `bun-version`, or a step of
  `biomejs/setup-biome` a `version`, other than the one devenv.nix
  asserts, as eddy's `root:pages` holds its workflow's bun. It reads
  files alone, runs no test and reaches no network.
- Each new check has its cases, `root:commits-cases` and
  `root:workflow-tools-cases`, tagged `check-fast` alone: they are
  tests, and no gate runs a test.
- The job `conventional` of `.github/workflows/ci.yml` is removed. CI
  checks no commit.
- `CLAUDE.md` and `.moon/workspace.yml` name the two checks among the
  gate's and their cases among the fast layer's.

Out of scope, each a later unit of this bolt:

- The list of projects that the job `fast` runs.
- The commit hashes of the workflows' actions.
- The tag `devenv` on the root's tasks that need the shell.

`root:toolchain`, `root:release` and `root:release-cases` stay
`check-fast` alone, run by hand.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workflow-tools`: the requirement of the job `conventional` is
  removed, and a requirement adds `root:workflow-tools`, which holds the
  workflows' bun and Biome to devenv.nix's pins.
- `versioning`: a requirement adds `root:commits`, which checks the
  commits since the newest release tag with the commit hook's convco,
  and the scenario "A push to main" no longer says that `ci.yml` checks
  the commits.

## Impact

- `devenv.nix`: convco, bun and Biome named and asserted; the hook's
  package set.
- New `check-commits.sh`, `check-commits-cases.sh`,
  `check-workflow-tools.sh` and `check-workflow-tools-cases.sh`, and
  their four tasks in `moon.yml`.
- `.github/workflows/ci.yml`: the job `conventional` removed; the
  comments of the bun and Biome steps name `root:workflow-tools`.
  `.github/workflows/pages.yml`: the comment of the bun step names it.
- `CLAUDE.md`, `.moon/workspace.yml`.
