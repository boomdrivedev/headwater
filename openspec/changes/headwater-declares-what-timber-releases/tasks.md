# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The design's decision numbers are in brackets.
Each command runs from the root of the place, as written. A comment in a
script, in `moon.yml` or in `.config/timber.toml` says its point, and
names a rule only as a claim in Boom, by the claim's name, as design.md
names it (`a-code-comment-says-its-point-or-names-a-claim`). No site page
says how headwater itself is released, so no page of the site changes.

## 1. The policy, its check and its record

- [x] 1.1 Write `check-release.sh [<root>]`, `<root>` the folder of the
  script by default, which holds the tree at `<root>` to the spec
  `versioning`'s requirements "timber's policy declares headwater as one
  component", "The component's paths are what headwater's package is
  built from" and "timber's policy gives headwater's bump", as design
  decision 6 says [6]. It reads `.config/timber.toml`, `Cargo.toml` and
  `cliff.toml` as JSON with `builtins.fromTOML` by devenv's nix,
  offline and read-only against a dummy store, with nix's
  configuration and caches in a scratch folder of its own under
  `${SLUICE_TMP:-${TMPDIR:-/tmp}}`, removed on exit; it reads the JSON
  with jq, and the `./<path>` names of `flake.nix` outside its comments.
  It prints one line `release: <file>: <what>` to standard error for
  each finding and exits 1, or prints one line that says what holds and
  exits 0. A missing or unreadable file is a finding that names it, and
  a missing `.config/timber.toml` says that timber would take the whole
  tree as one component, `repository`, under its given rule. The root's
  `moon.yml` runs it as `release`: `command: 'sh check-release.sh'`,
  inputs `/.config/timber.toml`, `/Cargo.toml`, `/cliff.toml`,
  `/flake.nix`, `/check-release.sh`, `/devenv.nix` and `/devenv.lock`,
  `tags: [check-fast]`, `runFromWorkspaceRoot: true`, with a comment
  above it in the form of `licenses`'s that says what it holds. Check:
  `devenv shell -- treefmt --ci check-release.sh` exits 0, and
  `devenv shell -- moon run root:release` fails with the one line
  `release: .config/timber.toml: ...` that says there is none, since the
  policy comes at 1.2.
- [x] 1.2 Write `.config/timber.toml` as design decisions 1 to 4 give
  it: one `[[component]]` with `name = "headwater"`, `outputs = []`, the
  seven paths of decision 2 in that order and `prefix = "v"`, with no
  `projections` and no `[build.outputs]`; and `[version]` with
  `features_always_bump_minor = true` and
  `breaking_always_bump_major = false` [1-4]. Its head comment says that
  this is timber's policy for headwater, read at a landed revision of
  main, that timber's publish names, tags and records each version from
  it and nothing of the tree or its workflows does, and that main's job
  adds the signer, the acceptance and any installation, naming
  `the-policy-is-read-from-a-landed-revision`,
  `no-file-of-a-tree-carries-a-version`,
  `a-versions-tag-names-the-commit-that-main-landed` and
  `mains-ci-job-runs-timber-follow-after-its-publish`. The comment above
  the component says why it packs no output and why its paths are what
  the package is built from, naming
  `the-flakes-set-is-each-tool-at-a-release-tag` and
  `plugins-come-from-the-tools-flake`; the one above `[version]` says
  that it is `cliff.toml`'s `[bump]`, and why. They follow the form of
  the comments of crew's and Boomdrive's `.config/timber.toml`. Check:
  `devenv shell -- treefmt --ci .config/timber.toml` exits 0, and
  `devenv shell -- moon run root:release` passes.
- [x] 1.3 Write `check-release-cases.sh`, which holds
  `check-release.sh` to each scenario of the three requirements, as
  design decision 6 says [6]. Each case is a scratch folder of its own,
  under `${SLUICE_TMP:-${TMPDIR:-/tmp}}` and removed on exit, holding a
  copy of the tree's `.config/timber.toml`, `Cargo.toml`, `cliff.toml`
  and `flake.nix` with one break planted. The first case plants none and
  passes. The others are the spec's: no `.config/timber.toml`; a policy
  that is not TOML; a second `[[component]]`; the name `cli`;
  `outputs = ["headwater.tar.gz"]`; a `projections` table; a
  `[build.outputs]` table; `prefix = "headwater-v"`; the paths without
  `crates/**`, without `plugins/**`, without `.prototools`, and without
  `flake.lock`; a `Cargo.toml` whose `[workspace]` names a member
  `tools/extra`; a `flake.nix` that reads `./nix/extra.nix`; the paths
  with `site/**`, with `openspec/**`, and with `**` added; a policy with
  no `[version]`, one with `breaking_always_bump_major = true`, and one
  with `features_always_bump_minor = false`; and a `cliff.toml` with
  `breaking_always_bump_major = true`. It runs `check-release.sh` over
  each folder and fails naming the case where its exit is not the
  case's, or where its words do not name the file and the break, and
  passes with one line that gives the number of cases. The root's
  `moon.yml` runs it as `release-cases`:
  `command: 'sh check-release-cases.sh'`, inputs `/check-release.sh`,
  `/check-release-cases.sh`, `/.config/timber.toml`, `/Cargo.toml`,
  `/cliff.toml`, `/flake.nix`, `/devenv.nix` and `/devenv.lock`,
  `tags: [check-fast]`, `runFromWorkspaceRoot: true`, with a comment
  above it that says what it holds. Check:
  `devenv shell -- treefmt --ci check-release-cases.sh` exits 0, and
  `devenv shell -- moon run root:release-cases` passes.
- [x] 1.4 `CLAUDE.md`'s `check-fast` row gives the root's tasks as its
  format (treefmt), crates' licenses (cargo-deny), toolchain, and
  timber's policy for headwater with that check's cases, and the
  `check-fast` lines of `.moon/workspace.yml`'s head comment say the
  same [7]. Check: `devenv shell -- treefmt --ci .moon/workspace.yml`
  exits 0, and `git grep -n "timber's policy" -- CLAUDE.md .moon/workspace.yml`
  prints a line of each; `CLAUDE.md` is read by hand, since no task
  reads Markdown (`no-task-reads-markdown`).
- [x] 1.5 `CLAUDE.md`'s "Releases" section adds that
  `.config/timber.toml` declares headwater as one component that packs
  no output, over what its package is built from, with the prefix `v`
  and `cliff.toml`'s bump, that `root:release` holds it, and that main's
  job adds its signer [7]. Check:
  `git grep -n 'config/timber.toml' -- CLAUDE.md` prints a line of the
  section, and the section is read by hand, since no task reads
  Markdown.
- [ ] 1.6 Write
  `docs/adr/0018-headwater-is-one-timber-component-over-what-its-package-is-built-from.md`,
  a MADR record in the form of record 0017: `number: 18`, the title
  "headwater is one timber component over what its package is built
  from", `status: proposed`, the date, and as decision-makers this
  change's design and its apply stage [7]. Its status line says that it
  is proposed until the user has seen it as a record, and that it is
  proposed to Boom as the decision
  `headwater-is-one-timber-component-over-what-its-package-is-built-from@67563b8b6c30`.
  Its context cites the claims of proposal.md's Why. Its options and
  outcome are design decisions 1 to 6, each with the paths not taken.
  Check: `head -4 docs/adr/0018-*.md` shows `number: 18`, the title and
  `status: proposed`, and the record is read by hand, since no task
  reads Markdown.
