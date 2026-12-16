# Design

## Context

The rulings of boomdrive-design on batch 257 for this bolt, under
`tools-at-their-pinned-versions@274efe1244ff` (see proposal.md, Why),
fix what the change does: one convco checks every commit, at the
hook's version, config and flags, and a check that the gate runs holds
the workflows' bun and Biome to the tree's pin. The decisions below are
the code stage's own, made on the rulings and the written rules, and
cheap to change.

The commit-msg hook is git-hooks.nix's `convco`: its entry runs
`convco check --from-stdin --config .versionrc` over the message, with
the package `pkgs.convco`, 0.6.3 at devenv.lock. Every commit since
`v0.4.0`, and every commit of the history, passes that convco.

## Goals / Non-Goals

**Goals:** the hook and `root:commits` run one convco package; the
workflows' bun and Biome fail the gate where they leave devenv.nix's
asserts.

**Non-Goals:** `root:toolchain` reads none of the three new pins, since
it stays run by hand; the units the proposal leaves out.

## Decisions

### D1. devenv.nix names each version and asserts it, as it does cargo-deny's

`convco`, `bun` and `biome` are each `assert pkgs.<tool>.version ==
"<version>"; pkgs.<tool>`, the form devenv.nix gives cargo-deny and
eddy's devenv.nix gives bun. The hook's package is the asserted convco,
set by `git-hooks.hooks.convco.package`, and the shell's `packages`
hold the same convco, so `root:commits` runs the hook's binary.

- Not taken: a `let` binding of each version and an assert on it, as
  boomdrive's devenv.nix does. `check-workflow-tools.sh` and
  `check-toolchain.sh` read one assert line per tool, so the version
  and its assert stay on one line.
- Not taken: convco 0.7.2, the release CI ran. The ruling takes the
  hook's version.

### D2. root:commits runs the hook's flags over the commits since the newest release tag

`check-commits.sh` runs `convco check --config .versionrc` over
`<tag>..HEAD`, `<tag>` the newest `v<major>.<minor>.<patch>` by
version, as boomdrive's `check-commits.sh` finds it, else over every
commit. The task has no inputs and `cache: false`: it reads the
history, which no input names, so moon finds it affected by every
file and never replays it.

- Not taken: `--ignore-reverts`, which boomdrive's check passes. The
  hook passes no such flag, so a message that `git revert` wrote fails
  the hook, and it fails `root:commits` too.
- Not taken: `--merges`. Neither the hook's flags nor boomdrive's
  check include it, and convco leaves merges out by default.
- Not taken: `main..HEAD`. A gate's checkout may hold no local `main`,
  and the tags reach the same commits that main took.

### D3. root:workflow-tools reads every workflow, not one

`check-workflow-tools.sh` reads each `*.yml` and `*.yaml` under
`.github/workflows`, the steps of every job, so a new workflow that
sets up bun or Biome is held too. It reads the step's `uses`, and the
`bun-version` or `version` of its `with`, line by line as yamlfmt lays
a workflow out, and the version from devenv.nix's assert line. Each
break is one line, `check-workflow-tools: <workflow>:<line>: <what>`.
It takes the folder of workflows and the devenv.nix as `$1` and `$2`,
the tree's where none is given, so its cases run it over copies.

- Not taken: eddy's checks of the job's other steps (no Nix, no Vale,
  site:build's command). The ruling asks for the versions alone.

### D4. Each new check has its cases, run by hand

`root:commits-cases` runs `check-commits.sh` in scratch git
repositories, and `root:workflow-tools-cases` runs
`check-workflow-tools.sh` over copies of the tree's workflows and
devenv.nix, each with one break planted
(`wrong-input-is-one-table-of-cases-for-each-input`), as
`root:release-cases` holds `root:release`. They are tests, tagged
`check-fast` alone.

## Risks / Trade-offs

- [The gate's checkout holds no tags] → `root:commits` checks every
  commit, all of which pass today; a gate that drops the tags shows as
  a slower run, not a wrong verdict.
- [A workflow laid out other than yamlfmt lays it] → root:format runs
  yamlfmt over every workflow in the same gate, so the layout the
  script reads is the one the gate keeps.
