# Verify: headwater-reads-every-ecosystems-dependencies

This report covers the change as `change/headwater-reads-every-ecosystems-dependencies`
held it at 17ae3d1 on 2026-12-03. The whole checks pass and OpenSpec
passes. The change is still not archived: the work falls short of SHALL
clauses in five of its specs, and the site falls short of task 8.3.

## The whole checks

`devenv shell -- moon run ':#check-fast'` ran once at 17ae3d1 and
**passed**: 27 tasks, 5 of them cached, exit 0.

| project | format | lint | typecheck | test |
|---|---|---|---|---|
| `core` | passed | passed | passed | 128 passed (109 unit, 6 `tests/reading.rs`, 13 `tests/report.rs`) |
| `lookups` | passed | passed | passed | 36 passed (9 unit, 27 `tests/lookups.rs`) |
| `cli` | passed | passed | passed | 11 passed (`tests/scan.rs`) |
| `plugin-boomdrive` | passed | passed | passed | 6 passed (`tests/capture.rs`) |
| `nix` | | passed (cached) | passed (cached) | |
| `site` | passed | passed | passed | build passed (cached) |
| `root` | passed (treefmt) | | | toolchain passed; versions and release passed (cached) |

## OpenSpec

- `openspec instructions apply --change headwater-reads-every-ecosystems-dependencies --json`:
  state `all_done`, with each of the 50 tasks of `tasks.md` (1.1 to 9.2) done.
- `openspec validate headwater-reads-every-ecosystems-dependencies --strict`:
  `Change 'headwater-reads-every-ecosystems-dependencies' is valid`.

## Each spec against the work

Each requirement and scenario was read against the code and the tests
that cite it. In the table, "met" means the code does what the
scenario's THEN asks and a test asserts it. "Proof in part" means the
code does it but a test leaves a clause unasserted.

| capability | requirements | scenarios | met | proof in part | not met |
|---|---|---|---|---|---|
| `version-rules` | 6 | 16 | 15 | 1 | |
| `scan-report` | 3 | 6 | 6 | | |
| `repository-reading` | 2 | 6 | 6 | | |
| `tiers-declaration` | 1 | 2 | 1 | 1 | |
| `npm-description` | 6 | 10 | 9 | 1 | |
| `python-description` | 6 | 8 | 8 | | |
| `cargo-description` | 6 | 10 | 10 | | |
| `go-description` | 3 | 5 | 5 | | |
| `mise-description` | 6 | 10 | 10 | | |
| `github-actions-description` | 4 | 4 | 3 | 1 | |
| `container-image-description` | 4 | 5 | 5 | | |
| `watch-list-description` | 4 | 5 | 5 | | |
| `release-captures` | 2 | 5 | 4 | 1 | |
| `package-manager-lookups` | 9 | 13 | 11 | 2 | |
| `deps-dev-lookup` | 3 | 4 | 4 | | |
| `github-releases-lookup` | 2 | 4 | 4 | | |
| `timber-lookup` | 1 | 2 | 2 | | |
| `lookup-binding` | 5 | 6 | 6 | | |

Every scenario is met. The shortfalls below are SHALL clauses that no
scenario covers; each was traced through the code.

## What falls short

### SHALL clauses the code does not meet

1. **mise-description, "A mise identity": a `pipx:` tool that names no
   PyPI package.** The requirement gives a `pipx` tool a Package URL only
   where it "names a package of that registry", and says any other tool
   is unread. `mise.rs:196` gives every `pipx:` name `pkg:pypi/<name>`
   without checking that it names a package. `cargo:` has that check
   (`crate_name`, `mise.rs:186`). Two inputs, each read where it should
   be unread:
   - `"pipx:psf/black" = "24.10.0"` is read as `pkg:pypi/psf/black`,
     pinned at `24.10.0`.
   - `"pipx:git+https://github.com/psf/black.git"` is read as
     `pkg:pypi/git+https://github-com/psf/black-git`.
2. **npm-description and python-description, the pin: a GitHub commit
   read as a version.** The npm pin is the lockfile's version or
   unknown. The Python pin is the lock's version, a `==` version, or
   unknown. Both descriptions take a GitHub dependency's pin from its
   ref through `TagScheme::of_ref` (`version.rs:50-60`, called at
   `npm.rs:167` and `python.rs:295`). That function treats everything
   before the ref's first digit as a tag prefix:
   - `"cli": "github:acme/cli#4b7bdae"` is pinned at `4b7bdae`.
   - `#abcdef12` is pinned at `12`, under the prefix `abcdef`.
   - `#semver:^1.2.0` is pinned at `1.2.0`, under the prefix `semver:^`.
   - `tool @ git+https://github.com/acme/tool.git@4b7bdae` is pinned at
     `4b7bdae`.

   Cargo gives a `rev` an unknown pin naming it (`cargo.rs:330`), and the
   flake does the same for a revision. npm's and Python's specs do not
   say what a GitHub ref gives. A tag ref is read as the pin there too,
   in place of the lock's version.
3. **package-manager-lookups, "Go keeps the asker's flags": a `GOFLAGS`
   set by `go env -w` is dropped.** The lookup reads only the process
   variable (`golang.rs:50`) and always sets `GOFLAGS` on each `go list`
   (`golang.rs:70`). A `GOFLAGS` in the environment outranks the one
   Go's configuration file holds. So an asker who ran
   `go env -w GOFLAGS=-tags=integration`, and set none in the shell,
   gets each `go list` run with `GOFLAGS=-mod=readonly`, their flag
   dropped. Go applies a flag given on the command line after
   `GOFLAGS`, so `-mod=readonly` passed as an argument would keep
   either source of `GOFLAGS` as given. The spec's scenario names the
   variable, so the fix carries a change to the spec.
4. **npm-description, the pin: an alias in `pnpm-lock.yaml`.** pnpm
   writes an aliased importer's version with the package's name,
   `react: {specifier: npm:preact@^10.24.0, version: preact@10.24.3}`.
   `pnpm.rs:41-44` keeps only a version that starts with a digit, so
   the pin is unknown ("resolves no version for react"), not `10.24.3`.
   package-lock, bun and yarn each resolve an alias.
5. **npm-description, "An npm identity": `npm:` with a range alone.**
   `"react": "npm:^18.2.0"`, the npm protocol Yarn Berry writes with a
   range, is no alias `npm:<other>@<range>`. `alias_of`
   (`npm.rs:216-223`) gives the package `^18.2.0`, so the declaration
   has the identity `pkg:npm/^18.2.0` and no range. The spec makes it
   either `pkg:npm/react` at `^18.2.0` or unread, naming what it says.
6. **cargo-description, "The move Cargo spells": an inherited, renamed
   git dependency.** With the root's
   `wc = { package = "weir-capture", git = "https://github.com/boomdrivedev/weir", tag = "v0.3.0" }`
   and the member's `wc = { workspace = true }`, the declaration's
   `says` is `{ workspace = true }` (`cargo.rs:294-297`).
   `describe_move` (`cargo.rs:404-407`) finds no `package` in it and
   falls back to the key, giving `cargo update -p wc`, which names no
   package. It should be `cargo update -p weir-capture`.
7. **cargo-description, "The pin is the version Cargo.lock resolves": a
   package its workspace excludes.** `workspace_of`
   (`cargo.rs:237-248`) takes the nearest `[workspace]` above a package
   and reads neither `[workspace] exclude` nor `package.workspace`.
   Example: the root declares `[workspace] members = ["crates/a"]
   exclude = ["fuzz"]`, and `fuzz/Cargo.toml`, which has no
   `[workspace]`, names `libfuzzer-sys = "0.4"` with a tracked
   `fuzz/Cargo.lock` resolving `0.4.7`. The code takes the root's lock,
   so the pin is unknown. Cargo makes an excluded package its own
   workspace, beside its own lock.

### A task the work falls short of

8. **Task 8.3, the site's commands.** `site/src/content/docs/how-it-works.mdx`
   names each command that lists versions, but not the probes D4 runs
   (`npm --version`, `go version`, `mise --version`). The
   package-manager-lookups spec now names those probes too. The page
   says headwater runs these commands and stops each at thirty seconds,
   so a reader takes the list as complete.

### Clauses no test asserts

The code does each of these; no test shows it.

- **version-rules, "A tag of a PyPI identity's upstream":** that GitHub's
  `2.0.0rc1` and the Python index's are one release
  (`report.rs:300`). `c1_a_stated_upstreams_tag_in_pep_440s_spelling`
  asserts the spelling alone.
- **tiers-declaration, "A misspelt description":** no test reads a
  checkout bound to `npn`. `sixty_seven_a_misspelt_binding_is_refused`
  asserts only the refusal's words. No test shows the tiers declaration
  unread, or every recognising description bound as if no file stood.
- **npm-description, "Inside and outside the range":**
  `sixty_six_inside_and_outside_the_range` passes `inside` by hand. No
  test judges `18.3.1` inside `^18.2.0` on the way to the move.
- **github-actions-description, "A full version, a major tag and a
  commit":** the reason is asserted to say "commit", but not to name the
  SHA.
- **package-manager-lookups:**
  - "What Go is given": no lookup test sets the asker's `GOFLAGS`.
    `c3_go_lists_retracted_versions_withdrawn` asserts only that each
    `GOFLAGS` ends in `-mod=readonly`.
  - "An index from the environment": no test shows `environment_index`
    reading the process environment (`python_index.rs:47-49`).
- **release-captures, "Two newer releases of sluice":**
  `c12_one_capture_per_newer_release_passes_the_pack` asserts the source
  `release` only for `0.97.5`.

### Where the spec and the code read apart

- npm's `<owner>/<repo>` shorthand is read as `pkg:github`
  (`npm.rs:250`). The spec names only `github:` and a git URL on
  `github.com`, and says any other is unread.
- npm's move for a GitHub declaration is
  `npm install <name>@github:<owner>/<repo>#<tag>`, and for an alias
  `npm install <name>@npm:<package>@<version>` (`npm.rs:292-305`). The
  spec gives `npm install <name>@<version>` for every move outside the
  range.
- The Go lookup's probe, `go version`, runs without `-mod=readonly`.
  "Go keeps the asker's flags" says each command does.
- One lookup's `false` prerelease mark outweighs the version's own rules
  (`report.rs:396-406`), and GitHub's lookup always gives a mark. Take a
  `pkg:pypi` identity with an upstream on GitHub, where GitHub lists
  `v2.0.0rc1` without marking it a prerelease. Its one release is no
  prerelease, though PEP 440 marks it one. "Where a lookup gives no
  prerelease mark" reads either way.
