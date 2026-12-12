# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The design's decision numbers are in brackets.
Each command runs from the root of the place, as written. A test is
named for its scenario in snake case, after the number of the clause
that its requirement cites, as the crate's tests are. Each doc comment
says its point or names the claims it rests on, by the names that
design.md gives. The revision that a fixture gives for headwater is
`9c1786a960ddfa50f30e8739c1130313336b0c18`. No site page says how
headwater itself is released, so no page changes.

## 1. No manifest names a version

- [x] 1.1 `Cargo.toml`'s `[workspace.package]` holds `edition` and
  `license` and no `version`, and the comment above it, on main's
  `0.0.0`, goes. The `[package]` of `crates/headwater-core`,
  `crates/headwater-lookups`, `crates/headwater-store`,
  `crates/headwater` and `plugins/boomdrive` holds no
  `version.workspace = true` [1]. `Cargo.lock` does not change. Check:
  `devenv shell -- cargo metadata --format-version 1 --no-deps --locked | jq -r '.packages[] | "\(.name) \(.version)"'`
  prints the five crates, each at `0.0.0`, and
  `git diff --exit-code Cargo.lock` exits 0.

## 2. The binary, the report and the event name the revision

- [x] 2.1 `crates/headwater/src/main.rs` replaces `VERSION` with
  `VERSION_LINE`, `concat!("revision ", env!("HEADWATER_REVISION"),
  ", built by ", env!("HEADWATER_BUILD"))`, and gives clap
  `version = VERSION_LINE`. Its doc names
  `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`.
  `build.rs`'s module doc says that the binary names the revision it was
  built from and the build that made it, never a version, and no longer
  names the version cargo gives [2]. In `crates/headwater/tests/scan.rs`,
  `the_binary_names_its_version_and_revision` becomes
  `the_binary_names_its_revision_and_its_build`, holding `versioning`'s
  "The version line" and "The short flag": `--version` prints one line,
  `headwater revision <revision>, built by rustc <release> for <target>`
  and a newline, and exits 0, `<revision>` is 40 hexadecimal digits or
  `unknown`, and the line holds no `0.0.0`; `-V` prints the same bytes.
  Check:
  `devenv shell -- moon run cli:test-files -- --test scan the_binary_names_its_revision_and_its_build`.
- [x] 2.2 `options()` in `crates/headwater/src/main.rs` gives
  `headwater: env!("HEADWATER_REVISION").to_string()` [3]. The docs of
  `Options::headwater` and `Report::headwater` in
  `crates/headwater-core/src/report.rs` say that it is the revision of
  headwater that derived the report (32). `options()` in
  `crates/headwater/tests/scan.rs` gives the fixtures' revision in place
  of `0.0.0`. Add `thirty_two_a_report_names_the_revision_that_derived_it`
  to `tests/scan.rs`, `scan-report`'s "The revision that derived it": the
  binary, run by `headwater_in` with `scan --json --repo` on an
  `image_checkout`, gives a report whose `headwater` is the revision that
  the same binary's `--version` line names. Check:
  `devenv shell -- moon run cli:test-files -- --test scan thirty_two_a_report_names_the_revision_that_derived_it`.
- [x] 2.3 The doc of `Findings::headwater` in
  `crates/headwater-core/src/held.rs` says that it is the revision of
  headwater that made the findings, and the module doc's example gives
  the fixtures' revision as its `headwater` [3]. The fixtures that give
  `headwater` `0.0.0` in `src/store/suite.rs`, `tests/held.rs` (both)
  and `tests/report.rs` give the fixtures' revision. Add
  `thirty_one_a_scans_event_names_the_revision_that_made_it` to
  `tests/held.rs`, `held-state`'s "The revision that made the findings":
  findings made with the fixtures' revision give it as their
  `headwater`. Check:
  `devenv shell -- moon run core:test-files -- --test held --test report --test store`.
- [x] 2.4 In `schema/v1/Scanned.schema.json`, `headwater`'s description
  is "The revision of headwater that made the findings: the commit that
  its binary names.", and the example's `headwater` is the fixtures'
  revision [3]. Write `crates/headwater-store/src/events/` again with
  `weir schema gen schema --rust crates/headwater-store/src/events`,
  weir built by
  `cargo install --locked --git https://github.com/boomdrivedev/weir --rev f06753b0dcf01838a9064d120dfe9dbb1be4b287 weir --root <scratch>`,
  the revision that `Cargo.toml` takes weir's crates at. Check:
  `devenv shell -- moon run store:schema-generated` and
  `devenv shell -- treefmt --fail-on-change schema`.
- [x] 2.5 The two fixtures of `plugins/boomdrive/tests/capture.rs` that
  give `headwater` `0.0.0` give the fixtures' revision [3]. Check:
  `devenv shell -- moon run plugin-boomdrive:test-files -- --test capture`.
- [x] 2.6 `HostHttp::default()` in
  `crates/headwater-lookups/src/seams.rs` sends the user agent
  `headwater (+https://github.com/boomdrivedev/headwater)`, and its
  comment says that the agent names headwater and its home, and no
  version [4]. Check:
  `devenv shell -- moon run lookups:lint lookups:typecheck`, and
  `git grep -n CARGO_PKG_VERSION -- crates plugins` prints nothing.

## 3. headwater releases nothing itself

- [x] 3.1 In `.github/workflows/ci.yml`, the jobs `version`, `binaries`
  and `release` go [5]. The `build` job no longer evaluates the
  package's version. After `nix build .#default`, its case holds
  `./result/bin/headwater --version` to
  `"headwater revision $(git rev-parse HEAD), built by "*`, and
  otherwise fails saying what the binary said and the commit it was
  built from. The head comment says that the workflow builds the flake,
  runs the fast layer and checks the Conventional Commits, that
  headwater releases nothing itself, and that git-cliff, in timber's
  publish, names each version, which timber tags on the commit main
  landed. `conventional`'s comment says that the older tags name release
  commits off main whose parents are main's, so its range still holds
  what main took since. Check: `devenv shell -- moon run root:format`,
  and
  `git grep -n -E 'release-commit|set-version|git tag|git push|gh release|0\.0\.0' -- .github/workflows/ci.yml`
  prints nothing.
- [x] 3.2 `git rm set-version.sh release-commit.sh check-versions.sh check-release.sh`,
  and the tasks `versions` and `release` go from the root's `moon.yml`
  [5]. The comments that name them say what stands: `nix/moon.yml`'s
  head names no `root:release`, `.moon/workspace.yml` lists the root's
  fast tasks as format and toolchain, and `treefmt.nix` calls the shell
  scripts the checks' scripts. Check: `devenv shell -- moon run root:format`,
  and
  `git grep -n -E 'set-version|release-commit|check-versions|check-release|root:versions|root:release|versions and release' -- moon.yml nix/moon.yml .moon/workspace.yml treefmt.nix`
  prints nothing.
- [x] 3.3 `flake.nix`'s package takes nixpkgs' SQLite, `pkgs.sqlite` in
  `buildInputs` and `pkgs.pkg-config` in `nativeBuildInputs`, on every
  platform, so that the SQLite bindings that LiveStore's crates build at
  each build find `sqlite3.h`, and the package builds again, as it has
  not since the store landed: main's CI `build` job fails on Linux and
  on macOS with `'sqlite3.h' file not found`. The comment above them
  says so. No requirement changes: `versioning`'s "A build of the flake"
  needs the package to build. Check:
  `devenv shell -- moon run nix:lint nix:typecheck`, and
  `nix build .#default --no-link` exits 0, run by hand, since it needs
  the nix daemon and the network, which no moon task has.
- [x] 3.4 `flake.nix`'s package takes `name = "headwater"` in place of
  `pname` and `inherit (workspace) version`, the `workspace` binding
  goes, and `env.HEADWATER_REVISION = revision` stays [6]. The head
  comment says that the package names no version, that the binary names
  the revision this gives it and the build that made it, and that timber
  names the version. Check:
  `devenv shell -- moon run nix:lint nix:typecheck`;
  `nix eval --raw .#default.name` prints `headwater`, and
  `nix eval .#default.version` fails for want of the attribute; and
  `"$(nix build .#default --no-link --print-out-paths)/bin/headwater" --version`
  prints `headwater revision `, the revision, `, built by rustc `. The
  last two need the nix daemon and the network, which no moon task has,
  so they are run by hand.
- [x] 3.5 `cliff.toml`'s tables stay as they are, and its head comment
  says: timber's publish renders each version's notes under this file;
  the version comes from timber's version rule, which counts only the
  tags that the landed commit reaches; the file names no output, so
  headwater takes no release commit
  (`a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`);
  and `release-preview` reckons with `[git]` and `[bump]` [7]. In
  `devenv.nix`, the comment on `pkgs.git-cliff` names `release-preview`
  and the notes' template, and `release-preview`'s comment and
  description say that it shows what timber's publish would name from
  here: the next version and its notes. Check:
  `devenv shell -- moon run root:format`, and
  `devenv shell -- release-preview` prints a version's heading and its
  notes, after which `git status --porcelain` shows no new file.
- [x] 3.6 `CLAUDE.md`'s "Releases" section says: no file of the tree
  carries a version; `headwater --version` names the revision and the
  build; git-cliff, in timber's publish, names the version of each
  landing that changes headwater, and timber tags the commit main
  landed; headwater's CI releases nothing; `cliff.toml` is the notes'
  template and names no output; and `devenv shell -- release-preview`
  shows what timber's publish would name. The table of layers gives the
  root's fast tasks as its format (treefmt) and toolchain. Check:
  `git grep -n -E '0\.0\.0|set-version|release-commit|versions and release' -- CLAUDE.md`
  prints nothing, and the section is read by hand, since no task reads
  Markdown (`no-task-reads-markdown`).
- [ ] 3.7 Write `docs/adr/0010-headwater-names-no-version-and-releases-nothing-itself.md`,
  a MADR record in the form of record 0008: `number: 10`, its title,
  `status: proposed`, the date, and as decision-makers this change's
  design and its apply stage [8]. Its context cites the five claims of
  proposal.md's Why. Its options and outcome are decisions 1 to 7, each
  with the paths not taken. Check: `head -4 docs/adr/0010-*.md` shows
  `number: 10`, the title and `status: proposed`, and the record is read
  by hand, since no task reads Markdown.
