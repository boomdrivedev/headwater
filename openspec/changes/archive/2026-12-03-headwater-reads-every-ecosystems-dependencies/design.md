# Design

## Context

The first version (archived change
`2026-11-19-headwater-reports-a-flakes-newer-releases`) is one derivation
over one reading: `report = derive(reading, answers, options)`. The
reading (`headwater_core::reading`) runs one description, `flake.rs`; the
order and the level are one Semantic Versioning function each
(`headwater_core::version`); the release lookup seam is
`ReleaseLookup::list_releases(&[Query])`, asked once per lookup with
every identity it answers for (`headwater::scan::ask`); and the lookups
are GitHub's GraphQL through `gh` and timber's serving process, each
behind a trait the tests replay (`GraphQl`, `StatusSource`).

What shapes this change: the statement's Part C names every profile but
leaves their file-level details open; Part A requires the order and the
level to be the dependency's own (6, 45, 70); 65 lets a lookup run on the
asker's host and read the checkout, writing nothing (5); 37 limits what
leaves the host to identities and versions; and the family's limit for a
call to a remote is thirty seconds a try, held by weir's `weir-bounded`,
which the weir revision the workspace pins (4b7bdae) already holds.

## Goals / Non-Goals

**Goals:**

- Every description of C.2 and its move, each a pure function over the
  files the checkout tracks, so its tests hand it fixtures inline.
- One place that knows each ecosystem's version rules, used by the pin,
  the derivation, the range marks and every lookup.
- The package-manager lookups and deps.dev behind seams the tests replay
  from recorded output, so no test starts a package manager or reaches
  the network.

**Non-Goals:**

- A dependency of a dependency: only what the repository's authors
  declare (section 8).
- `[tool.poetry.dependencies]` of Poetry before 2.0, npm's `overrides`
  and `resolutions`, Go's `replace` and `exclude`, and `mise.toml`'s
  other names (`.mise.toml`, `mise.local.toml`, `.config/mise.toml`): C.2
  names none of them.
- Credentials for a private Cargo registry: the Cargo index lookup sends
  none, and a registry that refuses is unreached.

## Decisions

### D1. The version rules are the core's, chosen by identity

`headwater_core::version` gains `Rules::of(&Identity, &TagScheme)`:
Semantic Versioning for `npm`, `cargo`, `golang` and `github`, PEP 440 for
`pypi`, the calendar version where the tag scheme says so, and none for
every other type. `order`, `level`, the prerelease grammar, the normal
spelling and the range test become methods of `Rules`, and
`Dependency::pin`, `report::derive` and every lookup call them. B.3's
**order** and **level** are answered by the core for every profile, as
the first version's D3 did for Semantic Versioning.

`TagScheme` gains `calendar: bool`, serialised only where true, so the
JSON form only gains a field (35). A Go version is spelled without its
`v` (C.1), and Go's move writes it back.

The grammars come from crates: `pep440_rs` for PEP 440 versions and
specifiers, `pep508_rs` for a requirement line, `node-semver` for npm's
range grammar, and `semver`, already a dependency, for Semantic
Versioning and Cargo's requirements.

*Alternatives.* Order inside each lookup, as B.3 reads: rejected, since
the package manager and deps.dev answer for one ecosystem and 45 requires
the same two versions to order the same way whoever lists them. Our own
parsers for PEP 440 and npm ranges: rejected, the grammars are large and
the crates are the ecosystems' own reference implementations in Rust.
Semantic Versioning for Maven, NuGet and RubyGems where both versions
parse: rejected, since C.3 names no rules for them and a misorder is a
false "newer"; until a change adds their rules, their releases are
undecided.

### D2. A description reads the files git tracks, handed to it

The reading asks git once, `git --no-optional-locks ls-files -z`, and
hands every description a `Files` view: the tracked paths, and each
file's bytes as they stand. Each description is
`read(&Files) -> Option<Deps>`, none where it recognises no file. The
flake description moves onto the same view. Tests build a `Files` from
inline text, so no fixture is a tracked file of a new type.

*Alternative.* Walk the checkout's directories: rejected, it reads
`node_modules`, `target` and untracked files, and needs ignore rules of
its own that git already keeps.

### D3. One module for each description, and what a declaration carries

`headwater-core` gains `npm.rs` (with a module for each lockfile:
`package-lock.json` and `npm-shrinkwrap.json`, `bun.lock`,
`pnpm-lock.yaml`, `yarn.lock` in its first and its Berry format),
`python.rs`, `cargo.rs`, `golang.rs`, `mise.rs`, `actions.rs`,
`container.rs` and `watch.rs`, each with its `PROFILE` name, and
`moves.rs` for **describe-move** (66), keyed by the declaration's
description.

`Declaration` gains two fields, each serialised only where set:
`registry`, the index a lock names for the package (`uv.lock`,
`poetry.lock`, `Cargo.lock`), and `tool`, the name a package manager
gives the dependency where it differs from the identity (a mise tool as
`mise.toml` writes it, and a Cargo git dependency's package, which its
move names). The existing `upstream` carries a stated GitHub
repository as its `pkg:github` identity. `Query` gains the same three,
taken from the dependency's first declaration that states each, the tool
from its first mise declaration, since mise's lookup alone asks by it. None of
them is sent anywhere: a registry is where a request goes, and the tool
is the argument of a command on the asker's host (37, 65).

`pnpm-lock.yaml` and Yarn Berry's lock are read with `serde_yaml_ng`.
A workflow's `uses:` and a Dockerfile's `FROM` are read line by line,
since a declaration's location is its line, and each is a scalar on one
line.

The table of mise's core tools is headwater's own: `node`
`nodejs/node`, `python` `python/cpython`, `go` `golang/go`, `ruby`
`ruby/ruby`, `rust` `rust-lang/rust`, `bun` `oven-sh/bun`, `deno`
`denoland/deno`, `zig` `ziglang/zig`, `erlang` `erlang/otp`, `elixir`
`elixir-lang/elixir` and `swift` `swiftlang/swift`. `java` names no one
upstream and is unread.

*Alternatives.* A short name of mise's registry resolved by asking `mise
registry`: rejected, a description's answer would then depend on the host
(42). A copy of mise's registry in headwater: deferred, a later change can
add it without changing a requirement but the mise spec's scenario for a
short name. An `aqua:` tool read as `pkg:github/<owner>/<repo>`: rejected,
aqua's registry names its own packages, not always a GitHub repository.
For an Action's moving major tag (`v4`), the pin `4`: rejected, it is no
single version, and every release would be undecided. For an npm or
Python dependency on GitHub, the pin its ref spells as a tag, as Cargo's
`tag` and a flake's ref give theirs: rejected, C.2 gives npm's and
Python's pin as the lock's, and a ref may name a commit or, in npm's
`semver:`, a range. The ref gives the tag scheme alone, where it spells a
tag; `TagScheme::of_ref` reads 7 to 40 hexadecimal digits holding a
letter as a commit, and a prefix holding anything but letters, digits,
`-`, `_`, `.` and `@` as no tag's.

For a container image, C.2's identity table has no row. Docker Hub's
image is `pkg:docker/<namespace>/<name>` as Package URL's `docker` type
spells it; another registry's host leads the namespace, since an identity
holds no qualifier (C.1). Package URL's own form,
`?repository_url=<host>`, is the path not taken; no lookup of this change
answers for `pkg:docker`, so the choice binds nothing yet.

### D4. A package manager runs from the checkout in the asker's environment

C.3 runs a package manager "in the repository's own shell", only where
entering it writes nothing. headwater enters no shell: it runs each
command with the checkout as its working directory and its own
environment as given, which is the repository's shell wherever the asker
works in it (direnv, devenv, a mise-activated session). Entering `devenv
shell` or `nix develop` itself would build, and write `.devenv` or
`.direnv` state beside the checkout, which C.3's condition forbids. The
decision is recorded as the repository's next decision record, proposed.

The command seam is `Run`: given a program, its arguments and the
working directory, it answers the output, that the program is not found,
or that the call was stopped. The real one runs each command through
`weir_bounded::output` with `weir_bounded::TRY_FOR`; the recorded one
answers from `crates/headwater-lookups/tests/answers/<lookup>/`, keyed by
the arguments. Each lookup probes its program once per scan
(`npm --version`, `go version`, `mise --version`), and one not found
answers for none of its identities, so deps.dev does (lookup-binding).

The commands:

- npm: `npm view <name> time versions --json`, one call an identity,
  since `npm view` takes one package. `npm outdated` is not run: the pin
  comes from the lockfile, and it gives only the wanted and latest
  versions. npm's deprecation is not withdrawal, so npm marks none.
- Go: `go list -m -versions -retracted -json <module>`, then one `go list
  -m -retracted -json <module>@v<version>…` for every listed version's
  date and retraction, each with `-mod=readonly` among its arguments, so
  Go writes nothing to `go.mod` or `go.sum`. Go applies a flag on the
  command line after every flag of `GOFLAGS`, and headwater gives Go no
  `GOFLAGS`, so the asker's own stands as given, whether the environment
  or `go env -w` sets it. `-mod=readonly` added to the `GOFLAGS` of the
  environment is the path not taken: a `GOFLAGS` in the environment
  outranks the one Go's configuration file holds, so it would drop a
  flag the asker set with `go env -w`.
- mise: `mise ls-remote --json --prerelease <tool>`.

A lookup asks up to eight identities at once, in scoped threads, each
call bounded on its own.

### D5. The indexes and deps.dev through one HTTP seam

`Http`: given a URL and its headers, the status and the body, or why
none came. The real one is `ureq` with rustls, its whole call bounded by
`weir_bounded::TRY_FOR`; the recorded one answers from
`tests/answers/<lookup>/`.

- Python: the JSON simple API (PEP 691), `Accept:
  application/vnd.pypi.simple.v1+json`, at `<index>/<name>/`; versions
  from the files' names, PEP 700's `versions` where given; a version's
  date its first file's `upload-time`, and withdrawn where every file is
  yanked. The index's credentials are only the user information of an
  index URL the environment names.
- Cargo: the sparse index's path for the name, read line by line; the
  date `pubtime` where the line gives it; `yanked` as withdrawn. The lock's
  `registry+https://github.com/rust-lang/crates.io-index` is crates.io,
  read at `https://index.crates.io/`.
- deps.dev: `GET https://api.deps.dev/v3/systems/<system>/packages/<name>`,
  the name percent-encoded, one request an identity, with no key.
  deps.dev's batch, `/v3alpha/purlbatch`, takes only Package URLs that
  carry a version, so it cannot list a package's versions: C.3's
  "batched" is not met, and this change tells the design role so.
  deps.dev's `isDeprecated` is not withdrawal, and marks nothing.

*Alternative.* `curl` through `weir-bounded`, as the command seam:
rejected, since `curl` and its configuration differ by host, and
section 9 asks for one static binary.

### D6. The scan gives each identity its lookups

`headwater::scan::lookup_for` becomes `lookups_for(config, dependency,
running)`, a list: timber alone where the binding names it; else the
package-manager lookup of the identity's type, or `mise` for an identity
a mise declaration names, where bound and running; else `deps-dev` for a
type it holds, while bound; and `github-releases` beside them for a
`pkg:github` identity or a stated GitHub upstream. `Lookups` gains a `Run`
and an `Http`, recorded in the tests. The GitHub lookup reads a query's
`upstream` before its identity, so a watch-list entry naming an npm
package lists its GitHub releases (S11).

### D7. The capture's key and move

`plugins/boomdrive` keys a release of a dependency the watch-list
description declares by its label, `release/<label>/<version>`, the key
swancloud's release records use (section 9), and adds the fact `move`,
the distinct moves its declarations' ecosystems spell, as text, where
any does (66).

## Risks / Trade-offs

- [`ureq` brings rustls, whose crypto provider builds C] → the flake's
  package is built in the task that adds it, and the provider is the one
  that builds in the Nix sandbox with the toolchain the flake pins.
- [A repository of hundreds of npm packages makes hundreds of `npm view`
  calls] → eight at once, each bounded; the held state of a later change
  makes a scan reach only the lookups of due tiers.
- [`go list` in a module whose `go` line asks for a newer toolchain may
  download one] → that writes only Go's own cache, outside the checkout
  (5); a refusal is unreached with Go's words.
- [`mise` refuses a `mise.toml` it does not trust] → the identity is
  unreached with mise's words, and GitHub's releases still answer for it.
- [Most `mise.toml` tools are short names of mise's registry, unread
  here] → the reason says which backend form to write; a copy of mise's
  registry is the later fix (D3).
- [A range its grammar cannot read gives no mark] → the release is still
  held (56), and the declaration's range is in the report for a person
  to read.
- [C.2's identity table has no row for a container image, and C.3's
  deps.dev row says "batched"] → D3 and D5 decide them here, and the
  stage that writes this change tells the design role that both rows
  want amending in the statement.

## Migration Plan

None. The report's form only gains fields: `registry` and `tool` on a
declaration, `calendar` on a tag scheme, and the binding's new lookup
names (35). A repository that bound `release_lookups` before keeps its
lookups; one that bound none now has every lookup of its ecosystems.
