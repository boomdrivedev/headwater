# Verify: headwater-reads-every-ecosystems-dependencies

The report on this change as `change/headwater-reads-every-ecosystems-dependencies`
holds it at c800eaf, on 2026-12-03. The change is not archived: the whole
checks fail, and the work falls short of requirements of its specs.

## The whole checks

`devenv shell -- moon run ':#check-fast'`, run once at c800eaf: **failed**,
`lookups:lint` with exit 101. moon stopped at that failure, so `core:lint`,
`cli:lint` and `plugin-boomdrive:lint` did not finish.

`cargo clippy -p headwater-lookups --all-targets -- -D warnings` refuses
`headwater-core` with two errors of `clippy::type_complexity`, which
`-D warnings` makes errors:

```text
error: very complex type used. Consider factoring parts into `type` definitions
  --> crates/headwater-core/src/python.rs:72:38
72 |     fn resolve(&self, name: &str) -> Option<Result<(String, Option<String>), Vec<String>>> {

error: very complex type used. Consider factoring parts into `type` definitions
  --> crates/headwater-core/src/reading.rs:20:25
20 | pub const DESCRIPTIONS: [(&str, fn(&Files) -> Option<Deps>); 9] = [

error: could not compile `headwater-core` (lib) due to 2 previous errors
```

Every other task of the layer passed:

| project | format | lint | typecheck | test |
|---|---|---|---|---|
| `core` | passed | not finished | passed | 109 passed (91 unit, 12 `tests/report.rs`, 6 `tests/reading.rs`) |
| `lookups` | passed | **failed** | passed | 28 passed (6 unit, 22 `tests/lookups.rs`) |
| `cli` | passed | not finished | passed | 9 passed (`tests/scan.rs`) |
| `plugin-boomdrive` | passed | not finished | passed | 6 passed (`tests/capture.rs`) |
| `nix` | | passed (cached) | passed (cached) | |
| `site` | passed | passed | passed | build passed (cached) |
| `root` | passed (treefmt) | | | toolchain, versions and release passed |

## OpenSpec

- `openspec instructions apply --change headwater-reads-every-ecosystems-dependencies --json`:
  state `all_done`, the 31 tasks of `tasks.md`, 1.1 to 9.1, each done.
- `openspec validate headwater-reads-every-ecosystems-dependencies --strict`:
  `Change 'headwater-reads-every-ecosystems-dependencies' is valid`.

## Each spec against the work

Each requirement and scenario was read against the code and the tests
that cite it. "Met" means the code does what the scenario's THEN asks and
a test asserts it; "proof in part" means the code does it and a test
leaves a clause unasserted.

| capability | requirements | scenarios | met | proof in part | not met |
|---|---|---|---|---|---|
| `version-rules` | 6 | 14 | 14 | | |
| `scan-report` | 3 | 6 | 6 | | |
| `repository-reading` | 2 | 6 | 5 | 1 | |
| `tiers-declaration` | 1 | 1 | 1 | | |
| `npm-description` | 5 | 9 | 8 | 1 | |
| `python-description` | 6 | 7 | 6 | 1 | |
| `cargo-description` | 6 | 9 | 9 | | |
| `go-description` | 3 | 4 | 3 | 1 | |
| `mise-description` | 5 | 7 | 7 | | |
| `github-actions-description` | 4 | 4 | 4 | | |
| `container-image-description` | 4 | 5 | 5 | | |
| `watch-list-description` | 4 | 4 | 4 | | |
| `release-captures` | 2 | 5 | 5 | | |
| `package-manager-lookups` | 8 | 11 | 5 | 5 | 1 |
| `deps-dev-lookup` | 3 | 4 | 4 | | |
| `github-releases-lookup` | 2 | 4 | 4 | | |
| `timber-lookup` | 1 | 2 | 2 | | |
| `lookup-binding` | 5 | 5 | 5 | | |

## What falls short

### The whole checks

1. **`lookups:lint` fails** on `crates/headwater-core/src/python.rs:72` and
   `crates/headwater-core/src/reading.rs:20`, as above.

### A scenario the work does not meet

2. **package-manager-lookups, "What npm is asked".** The scenario says the
   npm lookup runs `npm view react time versions --json` "and runs no
   other command", and the requirement that each lookup runs "only the
   read-only commands this spec names". The lookup also runs the probe
   `npm --version` (`crates/headwater-lookups/src/npm.rs:43`), and
   `sixty_five_npm_runs_read_only_in_the_checkout`
   (`crates/headwater-lookups/tests/lookups.rs:246-249`) asserts it does.
   `go version` (`golang.rs:47`) and `mise --version` (`mise.rs:45`) are
   the same. The probes are named in design D4 alone. The spec and the
   code must agree.

### A requirement's SHALL the code does not do

No scenario covers these; each was confirmed in the code.

3. **lookup-binding, "A package manager first".** `wanted`
   (`crates/headwater/src/scan.rs:136`) leaves out every identity
   `timber_for` names, whether timber is bound or not, while
   `lookups_for` (`scan.rs:88`) gives such an identity to timber only
   where timber is bound. With `release_lookups = ["github-releases",
   "mise"]` and sluice in `mise.toml` and in `[[timber]]`, mise is never
   probed, so sluice is not asked of mise; an npm identity so named goes
   to deps.dev in place of npm.
4. **version-rules, "A version in its ecosystem's normal spelling".**
   - The GitHub releases lookup spells each tag through
     `TagScheme::version_of` (`crates/headwater-lookups/src/github.rs:227`),
     which is Semantic Versioning's spelling whatever the identity's rules
     (`crates/headwater-core/src/version.rs:65-92`). A `pkg:pypi` identity
     with a stated GitHub upstream gets `2.0.0-rc.1` for PEP 440's
     `2.0.0rc1`, and the two accounts of one release stay apart, since
     releases merge by spelling (`report.rs:300`).
   - The mise description spells every pin by `Rules::Semver`
     (`crates/headwater-core/src/mise.rs:203-204`), a `pipx:` tool's
     `pkg:pypi` identity among them.
5. **npm, Python and Cargo descriptions: another host SHALL be unread.**
   GitHub is found as the substring `github.com`, not as the URL's host:
   `npm.rs:243`, `python.rs:361`, `cargo.rs:358`. `git+https://notgithub.com/a/b.git`
   is read as `pkg:github/a/b`; `https://github.example.com/a/b` in
   `Cargo.toml` as `pkg:github/.example.com/a`.
6. **cargo-description, the pin.** `Lock::resolve` (`cargo.rs:76-79`)
   takes the first entry of the name in the member's lock entry,
   whatever the declaration's requirement, so a package that depends on
   two versions of one crate (`rand = "0.8"` beside
   `rand07 = { package = "rand", version = "0.7" }`) has both
   declarations pinned at one version.
7. **npm-description, the repository's own.** A path written bare,
   `../shared` or `./pkg`, is no `workspace:`, `file:` or `link:` value,
   and is read as a declaration of npm's registry (`npm.rs:182-191`) in
   place of unread.
8. **go-description, a `go.mod` that does not parse.** Only a `require`
   line and an unclosed `require (` are refused (`golang.rs:78-133`); text
   that is no directive, or an unclosed `replace (`, `exclude (` or
   `retract (`, reads as no requirements and nothing unread.
9. **python-description, the pin of `==`.** `ruff==0.6.9,<1` has an
   unknown pin, since `python.rs:313-318` takes a pin only from a lone
   specifier.
10. **version-rules, a calendar version where the tag scheme says so.** A
    dependency's tag scheme is its first declaration's that states one
    (`declaration.rs:140-145`), and the flake, GitHub Actions and mise
    state theirs before the watch list (`reading.rs:20-30`), so a
    `calendar = true` watch-list entry that a flake input also declares
    is ordered by Semantic Versioning.
11. **mise-description, the identity.**
    - `core:node` falls to the catch-all (`mise.rs:180-184`) and is
      unread, not given the core tool's identity.
    - `java`, a core tool left out of the table by design D3, is unread
      as "a short name of mise's registry" (`mise.rs:161-165`), which it
      is not.
    - `cargo:https://github.com/x/y` passes `Identity::parse`
      (`mise.rs:173`) and gives `pkg:cargo/https://github.com/x/y`.
12. **watch-list-description, never dropped (1).** `[entry]` in place of
    `[[entry]]`, or a misspelt `[[entries]]`, drops every entry with
    nothing unread (`watch.rs:65-70`).
13. **package-manager-lookups, unreached says why.** `runs`
    (`crates/headwater-lookups/src/npm.rs:48-53`) takes a probe that exits
    non-zero or is stopped for one not found, and the reason says the
    program "is not found on the asker's path".
14. **package-manager-lookups, the asker's environment as given.** The Go
    lookup sets `GOFLAGS=-mod=readonly` (`golang.rs:24,52`), replacing
    any `GOFLAGS` the asker had. Design D4 means it; the spec does not
    say it.

### Clauses no test asserts

The code does each; no test shows it.

- **repository-reading, "An untracked manifest":** the untracked fixtures
  declare nothing, so no reading-level assertion shows npm skipping them
  (`crates/headwater-core/tests/reading.rs:159-181`).
- **npm, "A peer dependency"; go, "An indirect requirement":** `unread`
  is not asserted empty (`npm.rs:333`, `golang.rs:173`).
- **python, "Options and a broken line":** the unread's reason is not
  asserted (`python.rs:441`).
- **package-manager-lookups:**
  - "A command that hangs" is shown with npm, not `go list`, for one
    identity; no test shows another identity still answered, nor
    `HostRun` or `HostHttp` stopping at thirty seconds.
  - "An index from the environment" fills the field by hand; reading
    `UV_DEFAULT_INDEX`, `UV_INDEX_URL`, `PIP_INDEX_URL` in that order
    (`python_index.rs:39-43`), and a declared index before them, are
    untested.
  - "A retracted version", "A core tool" and "A yanked version" leave a
    date or a link of the scenario unasserted; `GOFLAGS` is never seen,
    since the recorded runner ignores the environment (`seams.rs:283`).
  - The working directory of Go and mise, eight at once, and crates.io
    for no registry are untested.
- **lookup-binding:** no scan test routes an npm or PyPI identity with a
  stated GitHub upstream to `github-releases` (`scan.rs:109-112`).
- **version-rules, the prerelease mark:** no `derive` test lists an
  unmarked prerelease (`report.rs:403-404`).
- **mise:** the label, and `ref:`, `path:` and `prefix:` versions.
  **actions:** the tag scheme, and a value with no owner and repository.
  **watch list:** the default `v` prefix, and an entry without `name` or
  `pin`. **release-captures:** the title and link.

### Where the spec and the code read apart

- `dependency_descriptions = []` binds no description (`reading.rs:81`),
  while `config.rs:236-237` says a binding that names none binds every
  one.
- A description or lookup name the binding misspells binds nothing and
  is refused by nothing (`config.rs:94`, `config.rs:238-244`).
- A description is named where it recognises a tracked file with no
  declaration in it (`reading.rs:48-50`); the spec says where it
  recognises a declaration.
