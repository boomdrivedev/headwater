# headwater

Reports every release newer than what a repository pins, with upstream's
notes and the advisories that name it. The design is the statement of
invariants in boomdrivedev/blueprints, `design/headwater/requirements.md`;
this repository cites its clauses by number and never restates them. The
design book is at https://boomdrivedev.github.io/blueprints/headwater/.

A first version is built: the core (`crates/headwater-core`), the release
lookups and the OSV advisory lookup (`crates/headwater-lookups`), the
store for each drive (`crates/headwater-store`), the command line
(`crates/headwater-command`), the program that hands it the name of its
build (`crates/headwater`) and the Boomdrive plugin's adapter
(`plugins/boomdrive`). It reads every dependency description of C.2,
and `devenv.lock` with its claims in `devenv.yaml` (`devenv.rs`, over
`flake.rs`'s reading of a Nix lock; record 0014); both descriptions
read a tool's archive input as a pin of the tool,
`pkg:github/<owner>/<repo>` at the tag its address names, one dependency
with the tool's input on GitHub: on timber's registry, its file named for
the repository or for the component that the binding's `[[timber]]` entry
names for it (record 0022), and on a GitHub release, its file of any name
(record 0030). It asks
each ecosystem's package manager, or deps.dev where none runs, beside
GitHub's releases and timber, asks only the tiers that are due by their
cadence, a whole number and one unit of an hour or more (record 0031),
and timber at each run about each dependency on a timber channel, which has no cadence and makes no tier due
(`headwater-scans-a-tier-only-once-its-cadence-has-passed`), writing such
an ask only where its answer changed, and keeps its held state in its store for the drive
(`stores/headwater_<drive>/` of `$XDG_STATE_HOME/headwater`, else
`~/.local/state/headwater`), each release's notes in its data folder
(`notes/` of `$XDG_DATA_HOME/headwater`, else `~/.local/share/headwater`),
and nothing in the clone's git directory. `headwater check` holds each
pin of each dependency that has a dependency channel, a `[[timber]]`
entry's channel or a `[[git]]` entry's branch, to that channel, through
the timber lookup and the branch lookup (`crates/headwater-lookups`,
`git.rs` and `channels.rs`), and writes nothing; with `--base <revision>`,
read from git's objects alone, a pin that the revision holds at the same
version is named and fails nothing, save where the change moves its channel
or takes its producer out of the settings: both sides are read under the
checkout's settings with the base's as their fallback; a channel that
nothing has moved is told from a misspelt one by the producer's policy, read
through `gh api` (`policy.rs`; record 0036); with `--onto <branch>`, a bolt's
channel, `alpha/<name>`, that the settings name is refused where the branch
is the default one, which the clone's HEAD names; `headwater bump` moves
a dependency on a branch only to the branch's head, and one on a timber
channel to the newest version that the parameters name of those the
channel holds, whatever its head is, and never back, with the steps by
hand from timber's notes of each version published since the pin and up to
that one (record 0024). It moves a flake input pinned at a tag to the tag
of that version, and a tool's archive inputs with it, by one command and in
one commit (record 0023), a version in a file's name with its tag. In the
first hour after a timber channel moved to a version, a capture and a bump
ask for each file that a move would name (`release_files.rs` in the core and
in the lookups): the capture offers no release of which one is not shown to
be there, and fails its package, so that it is run again, and the bump moves
none of the tool's inputs where one answers 404, with nothing left to do
(record 0030). A move that ends at any other version is not committed, and
where a git hook of the repository changed a commit the bump says so. A
dependency has nothing left to do where the checkout pins its version or a
newer one, where its channel moved back from the version, or where its
branch is at another commit; a bump of such ones alone exits 4, which the
kind `headwater/bump@2` ends with nothing submitted and no agent, on Flume
v0.66.1 or later (record 0026). A bump in conflict is made again by its own
script: it merges the revision that `FLUME_CONFLICT_REVISION` names, with the
base's copy of each file that its moves changed, and moves each dependency
again, and it leaves any other conflict to the agent of `fix`, at exit 5
(record 0027). Where each release in the parameters names the same `folder`, a
bump goes by that folder's pins and settings alone, undoes a move that changes a
tracked file outside it, and names the folder in its output and in each commit's
body (record 0037). A bump is refused whole, at exit 2, where the binding cannot be
read; a dependency that another unread declaration may declare is alone not
moved, at exit 1, and the bump names each other unread declaration of a type
it was asked to move (record 0032). The
timber lookup asks the host's timber its question `versions`, on its
socket, about the checkout's drive, and reads an error of timber's in the
tools' one form and in timber's form of before, and the moment of a move as
text in UTC and as a number of seconds (record 0025). timber says of each
version whether it holds a breaking change, and one after the pin, up to
the release, makes the release a major one, for the report, the store's
event and the capture alike (`breaking_changes.rs` in the core); one of
which timber could not read holds the release back, its package unread with
the reason, and one that says nothing is judged by its number (record
0028). A release held back is in the report as `held_back`, and
`headwater capture` offers it to a person at level `undecided`, under its
key and then `held-back`: at once where it fixes an advisory, else a day
after a run of the drive first could not read the version, which the store's
table `unread_versions` keeps (record 0029). A dependency on a branch is
pinned at the commit its locks record; a scan asks the branch lookup,
the release lookup `branch`, which offers it the branch's head, and the
bump moves it there (records 0013 to 0017). `.config/headwater.toml`'s
`[updates] ignore` names the packages the repository takes no update
of, outright or by a prefix ending in `/` (`config.rs`); a scan still
reports each, marked `ignored` (record 0018). `headwater capture`
(`crates/headwater-command/src/capture.rs`) reads each checkout of the drive its
configuration names, `--repo`, else `repositories`, else `repository`,
and offers each release once, in `offered_to` to each repository that
takes it, with the oldest pin's facts among them and each lookup that
lists it for any of them (`drive.rs` in the core; records 0019 to 0021). A
breaking change since the pin of any of them makes the capture a major one,
which the default rules send to a person, with each line that says what
broke in `breaking-changes`. The adapter's `trigger = "timber"` has a
millpond that knows the field run it at each move of a channel, others on
their schedule: `CAPTURE_TRIGGER` hands the run the event's number, which
each question to timber names, so that the answer holds that move, and a run
that timber did not answer in 120 seconds, or whose event it does not hold,
fails each such package, so that it is run again.
`headwater adapter --into <folder>` writes the adapter's declaration onto a
computer, naming the program by the full path it was started by, since
millpond trusts no other; the plugin's own `adapter.toml` keeps the bare name
(`declaration.rs` in the plugin; record 0033).
The plugin's default rules (`plugins/boomdrive/rules.toml`), each condition
under `match`, start a bump
at once for a patch or a minor that fixes an advisory or that a timber
channel lists, the second in each repository of `offered_to`, gather any
other patch or minor once a day, and send every other release to a
person. The store's events are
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
`sluice exec main -- check-openspec` and archived with `openspec archive`, so
the spec reconciles, in the same branch as the work. A fix or a chore
that changes what a spec states edits that spec's text in the same
commit as the fix. It writes no OpenSpec change: no proposal, no
design, no tasks and no archive. The person, 2026-12-18: "It just seems
ridiculous to write an OpenSpec change for what amounts to one tiny
config version fix". OpenSpec's skills
and commands under `.claude/` are tracked as the family's pinned
OpenSpec writes them (`openspec init --tools claude --profile custom`),
as timber's are.

## Builds are the scarce thing

An edit runs only the checks of its own part. That is a goal of this
repository, as much as a passing gate.

- Moon reuses a result when no input of the task changed, and every
  worktree of a clone shares those results. So a task names as inputs
  only the files that it reads, and a slow test or lint that names
  nearly every crate is a fault to mend, not a fact to live with. Here
  `command:lint` and `command:test` name every crate but `headwater`.
- Before you add a crate, a dependency between crates, or an input: ask
  which slow checks each later edit will then run. Put logic where few
  others depend on it, but none in `headwater`.
- See what an edit costs: `sluice exec main -- moon run <project>:<task>
  --summary`. A check of more than 30 seconds that ran though your edit
  can't change its answer goes into your report, with its input that is
  too wide.
- Run a build in the background and go on working.

When to run tests:

- Not after each edit. Finish a piece that can work, then test it once.
- Before you commit the piece: `sluice exec main -- moon run :test :lint
  --affected`. It runs only what your uncommitted edits touch. After a
  commit it finds nothing, so then add `--base origin/main`.
- After a failure, run the failed test alone until it passes.
- Then submit. A merge onto a bolt runs no tests, and main's gate runs the
  unit and the subcutaneous ones.
- Don't write tests to hold a shape that may still change.
- Start tests through Moon, not `cargo test`: a run past Moon reuses
  nothing and saves nothing. One test while you debug is the exception.

## Checks

Run a repository tool through the shell per command,
`devenv shell -- <command>`, and each build, check or test, however
quick or narrow, through sluice, `sluice exec main -- <command>`, which
runs it in the same shell and counts it in the host's cores and memory
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). moon
runs the checks, one task each, tagged by layer (`.moon/workspace.yml`), and `main` lands only through sluice.
`.config/policy.toml` extends the preset `boomdrive/prototype`, and
`.config/sluice.toml` requires what it asks, for the projects a candidate
affects: `#check-static` of every bolt, and `#check-static`, `#check-unit`
and `#check-subcutaneous` of `main`. A task's layer is what it touches,
never how long it takes
(`logic-is-tested-as-units-and-few-tests-run-the-binary`), and a task whose
suite holds tests of several layers carries each one's tag, so main's gate
runs the whole suite of each crate but `cli`:

| tag | what | who requires it |
|---|---|---|
| `check-static` | each project's format, lint and type check: each crate's rustfmt and clippy, which is its type check too (`one-task-per-check`); the flake's statix and its parse, which evaluates nothing; the site's Biome format and lint, astro check, and its build, which checks its links; the store's generated events against the schema (`store:schema-generated`); the root's treefmt, cargo-deny's read of the license of each crate the workspace's build resolves, against `deny.toml`, git-cliff's check of each commit's message since the newest release tag, under `cliff.toml` (`root:commits`), the drawing (`root:lint-structure`), the specs (`root:openspec`), and timber's policy and the workflows (`root:release`) with that check's cases (`root:release-cases`) | `main` and every bolt |
| `check-unit` | logic alone: `core:test`, `lookups:test`, `store:test`, `command:test`, `plugin-boomdrive:test` | `main` |
| `check-subcutaneous` | headwater's own parts together over stand-ins: `store:test`, `command:test`, `plugin-boomdrive:test`, and the cases of the script that builds the program's archives (`cli:dist-cases`) | `main` |
| `check-contract` | headwater's side against git, the system shell or a service's recorded answer: `core:test`, `lookups:test`, `plugin-boomdrive:test` | no branch by this tag |
| `check-e2e` | the program started from outside: `command:test`, `cli:test` | no branch by this tag |
| `check-openspec` | the root's specs, and each open change as it would archive (`root:openspec`), by plugin-openspec's program `check-openspec`, pinned in `devenv.yaml` | no branch by this tag: the task is in `check-static` |

The layers run on deneb, in the devenv shell. The tasks that sluice's
pool builds on GitHub's runners are off in every gate since 28 December
2026, until a Sluice that gives the new address of moon's plugins runs in
GitHub's jobs. Then main's gate and each bolt's require them again, all
together:
`site:release`, the site's archive, on linux-x64, and the program's three
archives, `cli:dist-x86_64-linux`, `cli:dist-aarch64-linux` and
`cli:dist-aarch64-darwin`, each on its own system, the Mac's on
`macos-15` as `pool-macos-arm64` and never on deneb, `macos-arm64`
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`). No gate
requires `nix:build`, the build of the flake's package with its
`--version` held to the tree: it runs by hand, on a host with Nix
(`nix-users-take-each-tool-from-the-boomdrive-flake`).

`sluice exec main` runs what main's gate requires, its tests among it, once
your work is committed, under the host's bound,
`sluice exec main -- moon run ':#check-static'` the static layer, and
`sluice exec main -- moon run <project>:<task>` one check, under the same
bound (`every-build-and-test-of-an-agent-counts-in-its-hosts-room`): the
projects are `core` (`crates/headwater-core`), `lookups` (`crates/headwater-lookups`), `store`
(`crates/headwater-store`), `command` (`crates/headwater-command`), `cli` (`crates/headwater`),
`plugin-boomdrive` (`plugins/boomdrive`), `nix`, `site` (`site/`) and
`root`. A project's `test` always runs its whole
suite and takes no argument after `--`; some of its tests run by its
`test-files`, which is never cached, as
`sluice exec main -- moon run core:test-files -- --test <file>` or a test
name (`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). No task
reads a Markdown file for its words (principle 16; record 0001).

## Structure

The drawing of the structure, in C4, is `structure/headwater.c4`, over the shared part that the shell lays in `.structure/`.
A box or an arrow changes in the commit that changes its code, and `root:lint-structure` checks the drawing.

## What other tools read

`answers/capture/` holds one file for each sort of line that `headwater
capture` prints, and one for a refusal, for the tests of the tools that read
them (record 0035). A change of what it prints makes them anew in its commit,
by `sluice exec main -- moon run command:answers`; `command:test` fails while
one differs.

## The site

`site/` is the Starlight site at https://headwater.boomdrive.dev, the
component `site` of timber's policy: each gate builds its archive,
`site:release`, on sluice's pool, off since 28 December 2026 (Checks),
and timber deploys each version that beta takes to its Worker,
`headwater-site`, through `cloudflare_workers`
(`site/wrangler.jsonc`). `site/README.md` says where its pages and
diagrams live.

## Releases

No file of the tree carries a version, and `headwater --version` prints
the version that its installer wrote in `headwater.version` beside the
program, where there is one, then the tree of the checkout it was built from
and the build that made it, and no commit
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
`a-tool-reads-its-version-from-the-package-that-installed-it`). Only
`crates/headwater` takes the name of its build, so a commit compiles no
library again, and a test starts the library's example `headwater`, whose
name is fixed. git-cliff, in
timber's publish, names the version of each landing that changes
headwater from its Conventional Commits, and timber tags the commit that
main landed. `.github/workflows/` holds three workflows and no other,
and `root:release` fails on a fourth
(`every-merge-and-each-deploy-runs-one-timber-workflow`,
`sluice-runs-in-a-workflow-by-its-own-action`). The workflow `timber`
(`.github/workflows/timber.yml`), which `timber init actions` writes from
the policy at main's landed head, is headwater's release: at each push
to `main`, and at each deploy the cloud dispatches, its one job's one
step, `boomdrivedev/timber-action@v1`, publishes the pushed head, follows
each version the publish named, and applies each installation, to the
registry and the drive that the organization's variables
`TIMBER_REGISTRY` and `TIMBER_DRIVE` name; its `registry` line is the
one line timber does not write, which timber-action's current major
requires. `sluice.yml` and `sluice-pr.yml` are sluice's pool: a gate's
run of `site:release` or of an archive of the program on GitHub's runner
by sluice's action, whose checks job pushes the archive's cache entry to timber's store by
timber-action's push step, then its signature by the action's `sign`,
and a pull request's head run. `sluice init actions --force` writes the
two from `.config/sluice.toml`, whose `[pools.forge]` names the action's
version, and keeps the push step. `cliff.toml` is the notes' template
and the rule of a commit's message, and names no output, so headwater
takes no release commit.
`devenv shell -- release-preview` shows what timber's publish would name
from here: the next version and its notes.

`.config/timber.toml` is timber's policy for headwater, read at a landed
revision of `main`. It declares headwater as a component of the program's
three archives, `headwater-x86_64-linux.tar.gz`,
`headwater-aarch64-linux.tar.gz` and `headwater-aarch64-darwin.tar.gz`,
each `headwater` alone. `cli:dist-<system>` builds each by
`crates/headwater/dist.sh`, with the zig and the cargo-zigbuild that
`.prototools` lists
(`the-linux-archives-build-with-zig-from-the-trees-pins`), and fails where
the program names no tree, a Linux one is not static or a Mac's links
outside the system. Boomdrive's flake builds headwater at the version's
tag beside them. The component's paths are what the archives and the
package are built from, and the inputs of the three tasks: the
workspace's manifest and lock, `crates/**` and `plugins/**`, the flake
and its lock, `rust-toolchain.toml` and `.prototools`, so a landing of the site, the specs or
the records alone makes no version of headwater. Its prefix is `v`, and
its `[version]` is `cliff.toml`'s `[bump]` (record 0018). Beside it, the
component `site` packs `headwater-site.tar.gz`, which `site:release`
builds, with the prefix `site-v`. Its signer `main` is the workflow `timber` on
`main`, by the job's ID token, for provenance and promotion, and its
signer `forge` is the workflow `sluice` on `main`, for the verdicts of
`site:release` and the three `cli:dist` tasks; its `[acceptance]` requires
`main`'s provenance and `forge`'s verdict of each archive, which the
publish takes from the pool's cache entry and never builds. headwater's
GitHub release, `[installations.headwater.github]`, which holds the three
archives, and the site's Worker,
`[installations.site.live]`, follow `beta`; stable moves only by a
person's promotion. `root:release` holds the policy to this, and the
workflows to the three, and `root:release-cases` holds that check.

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
gate's `root:commits` refuses any other. No git hook runs on a commit.
