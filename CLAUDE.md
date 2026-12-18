# headwater

Reports every release newer than what a repository pins, with upstream's
notes and the advisories that name it. The design is the statement of
invariants in boomdrivedev/blueprints, `design/headwater/requirements.md`;
this repository cites its clauses by number and never restates them. The
design book is at https://boomdrivedev.github.io/blueprints/headwater/.

A first version is built: the core (`crates/headwater-core`), the release
lookups and the OSV advisory lookup (`crates/headwater-lookups`), the
store for each drive (`crates/headwater-store`), the command line
(`crates/headwater`) and the Boomdrive plugin's adapter
(`plugins/boomdrive`). It reads every dependency description of C.2,
and `devenv.lock` with its claims in `devenv.yaml` (`devenv.rs`, over
`flake.rs`'s reading of a Nix lock; record 0014); the flake description
reads a tool's archive input on timber's registry as a pin of the tool,
`pkg:github/<owner>/<repo>` at the tag its address names, one dependency
with the tool's input on GitHub, its file named for the repository or
for the component that the binding's `[[timber]]` entry names for it
(record 0022). It asks
each ecosystem's package manager, or deps.dev where none runs, beside
GitHub's releases and timber, asks only the tiers that are due by their
cadence, and keeps its held state in its store for the drive
(`stores/headwater_<drive>/` of `$XDG_STATE_HOME/headwater`, else
`~/.local/state/headwater`), each release's notes in its data folder
(`notes/` of `$XDG_DATA_HOME/headwater`, else `~/.local/share/headwater`),
and nothing in the clone's git directory. `headwater check` holds each
pin of each dependency that has a dependency channel, a `[[timber]]`
entry's channel or a `[[git]]` entry's branch, to that channel, through
the timber lookup and the branch lookup (`crates/headwater-lookups`,
`git.rs` and `channels.rs`), and writes nothing; `headwater bump` moves
such a dependency only to its channel's head, and, where the channel is
a timber channel, moves a flake input pinned at a tag to the tag of the
head, and a tool's archive inputs with it, in one commit (record 0023). A dependency on a branch is
pinned at the commit its locks record; a scan asks the branch lookup,
the release lookup `branch`, which offers it the branch's head, and the
bump moves it there (records 0013 to 0017). `.config/headwater.toml`'s
`[updates] ignore` names the packages the repository takes no update
of, outright or by a prefix ending in `/` (`config.rs`); a scan still
reports each, marked `ignored` (record 0018). `headwater capture`
(`crates/headwater/src/capture.rs`) reads each checkout of the drive its
configuration names, `--repo`, else `repositories`, else `repository`,
and offers each release once, in `offered_to` to each repository that
takes it, with the oldest pin's facts among them (`drive.rs` in the core;
records 0019 to 0021). The store's events are
`schema/v1/`, whose Rust weir writes into
`crates/headwater-store/src/events/`. OSV (C.5) is the advisory lookup
bound: it answers for the Package URL types `npm`, `pypi`, `cargo`,
`golang`, `maven`, `nuget` and `gem`, so every other type's advisories,
each flake input's among them, are known to no lookup (record 0002 says
how headwater reaches it). The order of the rest is steps H4 to H7 of
`design/capture/plan.md` in boomdrivedev/blueprints.

## Rules

headwater's rules are written at plan step H2, into `docs/architecture/`
with `core.md` binding wherever a change is made, and then imported here.
The decisions behind them are `docs/adr/`, one MADR record each,
proposed until the user's yes. Until the rules are written,
boomdrivedev/blueprints `design/principles.md` binds.

## Specs

**Specs.** `openspec/specs/` holds headwater's capabilities as built. A
change, new behaviour designed as one, alters them through an OpenSpec
change: a proposal, a delta spec, and tasks, validated with
`openspec validate --strict` and archived with `openspec archive`, so
the spec reconciles, in the same branch as the work. A fix or a chore
that changes what a spec states edits that spec's text in the same
commit as the fix. It writes no OpenSpec change: no proposal, no
design, no tasks and no archive. The person, 2026-12-18: "It just seems
ridiculous to write an OpenSpec change for what amounts to one tiny
config version fix". OpenSpec's skills
and commands under `.claude/` are tracked as the family's pinned
OpenSpec writes them (`openspec init --tools claude --profile custom`),
as timber's are.

## Checks

Run a repository tool through the shell per command,
`devenv shell -- <command>`. moon runs the checks, one task each, tagged
by layer (`.moon/workspace.yml`), and `main` lands only through sluice.
`.config/sluice.toml` requires `#check-static` alone of every branch, for
the projects a candidate affects: no test, and no cargo, nix or site
build, runs in a gate (the user, 2026-12-03; record 0004). The layer
`check-fast` is for agents and people to run by hand:

| tag | what | who requires it |
|---|---|---|
| `check-static` | each project's format, lint and type check: each crate's rustfmt, clippy and cargo check; the flake's statix and its parse, which evaluates nothing; the site's Biome format and lint and astro check; the root's treefmt, cargo-deny's read of the license of each crate the workspace's build resolves, against `deny.toml`, the commit hook's convco over the commits since the newest release tag (`root:commits`), and the workflows' bun and Biome against the versions `devenv.nix` asserts (`root:workflow-tools`) | `main` and every bolt |
| `check-fast` | each crate's format, lint (clippy), type check and tests against recorded lookups; the flake's lint and type check; the site's format and lint (Biome), type check (astro check) and build; the root's format (treefmt), crates' licenses (cargo-deny), toolchain, commits (`root:commits`) and the workflows' tools (`root:workflow-tools`), each with its cases (`root:commits-cases`, `root:workflow-tools-cases`), and timber's policy for headwater (`root:release`) with that check's cases (`root:release-cases`) | no gate |

CI's job `fast` (`.github/workflows/ci.yml`) runs the `check-fast` tasks
of `core`, `lookups`, `store`, `cli`, `plugin-boomdrive` and `site`. The
fast checks of the flake and the root run only in the devenv shell on a
host: each needs Nix or a tool that only that shell gives, and no CI job
but the build of the flake's package installs Nix.

`devenv shell -- moon run ':#check-static'` runs what the gate requires,
`devenv shell -- moon run ':#check-fast'` the fast layer, and
`moon run <project>:<task>` one check: the projects are `core`
(`crates/headwater-core`), `lookups` (`crates/headwater-lookups`), `store`
(`crates/headwater-store`), `cli` (`crates/headwater`),
`plugin-boomdrive` (`plugins/boomdrive`), `nix`, `site` (`site/`) and
`root`. A project's `test` always runs its whole
suite and takes no argument after `--`; some of its tests run by its
`test-files`, which is never cached, as
`moon run core:test-files -- --test <file>` or a test name. Run the
tasks of each project that you changed, the tests among them, since no
gate runs a test. Once your work is committed, `sluice exec main` runs
the gate's checks under the host's bound. No task reads a Markdown file
for its words (principle 16; record 0001).

## The site

`site/` is the Starlight site at https://boomdrivedev.github.io/headwater,
published by `.github/workflows/pages.yml`. `site/README.md` says where
its pages and diagrams live.

## Releases

No file of the tree carries a version, and `headwater --version` names
the revision it was built from and the build that made it. git-cliff, in
timber's publish, names the version of each landing that changes
headwater from its Conventional Commits, and timber tags the commit that
main landed. headwater's CI (`.github/workflows/ci.yml`) releases
nothing: it builds the flake in its one job that installs Nix, runs the
fast checks of the crates, the plugin and the site with tools that it
gets without Nix, and checks no commit: `root:commits` checks them at
the gate, with the commit hook's convco. The workflow `publish` (`.github/workflows/publish.yml`) is
headwater's release: at each push to `main`, its one job's one step,
`boomdrivedev/timber-action@v1`, publishes the pushed head and follows
each version the publish named, to the registry and the drive that the
organization's variables `TIMBER_REGISTRY` and `TIMBER_DRIVE` name. It
holds no step of its own that installs timber, writes its settings, or
runs its publish or its follow. `cliff.toml` is the notes' template and
names no output, so headwater takes no release commit.
`devenv shell -- release-preview` shows what timber's publish would name
from here: the next version and its notes.

`.config/timber.toml` is timber's policy for headwater, read at a landed
revision of `main`. It declares headwater as one component that packs
no output, since each host takes headwater through Boomdrive's flake at
the version's tag. Its paths are what the package is built from: the
workspace's manifest and lock, `crates/**` and `plugins/**`, the flake
and its lock, and `.prototools`, so a landing of the site, the specs or
the records alone makes no version. Its prefix is `v`, and its
`[version]` is `cliff.toml`'s `[bump]`. `root:release` holds it to this,
and `root:release-cases` holds that check (record 0018). Its signer
`main` is the workflow `publish` on `main`, by the job's ID token, for
provenance and promotion, and its `[acceptance]` requires `main`'s
provenance; `root:release` holds both, and that the workflow is in the
tree (record 0019). No installation follows a channel of headwater.

## License

headwater is licensed MIT OR Apache-2.0, of which each user takes one,
`LICENSE-MIT` and `LICENSE-APACHE`, and its copyright line names MadSwan
LLC; a contribution comes in under the same licenses with a Developer
Certificate of Origin sign-off on each commit, as `CONTRIBUTING.md`
says (`each-tool-is-licensed-mit-or-apache-2-0`,
`each-tools-copyright-line-names-madswan-llc`,
`a-contribution-comes-in-with-a-dco-sign-off`). `root:licenses` reads
the license of each crate the workspace's build resolves with cargo-deny
against `deny.toml`, and fails a crate with none or with one off its
list (`a-tools-dependencies-leave-its-license-free`); a crate allowed a
license off the list is named there with its record, as
`version-ranges` is (record 0009).

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched; the
commit-msg hook refuses any other.
