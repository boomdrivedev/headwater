# Tasks

Run each command from the root of the place. A comment says its point
and names a rule only as a claim in Boom, by its name. No task reads a
Markdown file for its words: `CLAUDE.md` is read by hand.

## 1. One convco checks every commit

- [x] 1.1 In `devenv.nix`, name convco 0.6.3, bun 1.4.2 and Biome
  2.5.13, each asserted on nixpkgs' package [D1]. Set
  `git-hooks.hooks.convco.package` to the asserted convco, put it in
  `packages`, and put the asserted bun and Biome in `packages` in place
  of `pkgs.bun` and `pkgs.biome`. Check:
  `devenv shell -- sh -c 'convco --version; bun --version; biome --version'`
  prints 0.6.3, 1.4.2 and 2.5.13, and the entry of `convco` in
  `.pre-commit-config.yaml` runs the same convco store path as
  `devenv shell -- sh -c 'command -v convco'`.
- [x] 1.2 Write `check-commits.sh` and the task `root:commits`, tagged
  `check-fast` and `check-static`, with no inputs and `cache: false`
  [D2]. Check: `devenv shell -- moon run root:commits` passes.
- [x] 1.3 Write `check-commits-cases.sh` and the task
  `root:commits-cases`, tagged `check-fast`: a history that is
  conventional passes; a commit that is not, since the newest release
  tag, fails and is named; one before that tag passes; with no release
  tag every commit is checked; a `git revert` message fails, as the
  hook fails it [D4]. Check: `devenv shell -- moon run root:commits-cases`
  passes.
- [x] 1.4 Remove the job `conventional` from `.github/workflows/ci.yml`,
  and the head comment's sentence that names it. Check:
  `devenv shell -- treefmt --ci .github/workflows/ci.yml` exits 0 and
  `grep -c '^  conventional:' .github/workflows/ci.yml` prints `0`.

## 2. The workflows' bun and Biome are devenv.nix's

- [x] 2.1 Write `check-workflow-tools.sh` and the task
  `root:workflow-tools`, tagged `check-fast` and `check-static`, whose
  inputs are the script, `.github/workflows/**/*`, `devenv.nix` and
  `devenv.lock` [D3]. Name it in the comments of the bun and Biome steps
  of `ci.yml` and of the bun step of `pages.yml`. Check:
  `devenv shell -- moon run root:workflow-tools` passes.
- [x] 2.2 Write `check-workflow-tools-cases.sh` and the task
  `root:workflow-tools-cases`, tagged `check-fast`: the tree's files
  pass; a bun step of `ci.yml` or of `pages.yml` with another version or
  none fails; the Biome step with another version or none fails; a
  moved assert in devenv.nix fails each step of its tool; a devenv.nix
  with no assert of bun or of Biome fails [D4]. Check:
  `devenv shell -- moon run root:workflow-tools-cases` passes.

## 3. The docs and the gate

- [x] 3.1 Name `root:commits` and `root:workflow-tools` among the
  check-static tasks, and their cases among the check-fast tasks, in
  `CLAUDE.md` (the table of Checks, and the Releases section, which no
  longer says CI checks the commits) and the head comment of
  `.moon/workspace.yml`. Check: read by hand.
- [x] 3.2 Run the tasks of `root`: `devenv shell -- moon run
  root:format root:licenses root:commits root:workflow-tools
  root:commits-cases root:workflow-tools-cases`, and
  `devenv shell -- moon run ':#check-static'`. Each passes.
- [x] 3.3 Validate and archive: `openspec validate --strict
  headwaters-commits-and-tool-versions-are-checked-before-each-merge`,
  then `openspec archive -y
  headwaters-commits-and-tool-versions-are-checked-before-each-merge`.
