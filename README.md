# headwater

**Every release newer than what your repository pins, in upstream's own words.**

headwater reads what a repository declares, asks where each dependency is
published, and reports every release newer than the pin, with its notes and
the advisories that name it. The pin decides what is new: when a bump lands,
the pin moves and the release leaves the report. headwater never changes the
repository and never acts on a release. A person or an agent decides, and the
change is theirs.

> **Status: a first version.** It reads every dependency description of
> C.2: a Nix flake, npm, Python, Cargo, Go, mise, GitHub Actions, container
> images and a watch list; and a devenv lock, `devenv.lock`, with its
> claims in `devenv.yaml`. Either lock's file of a tool, on the tool's
> GitHub release or on timber's registry, is a pin of the tool. It asks each ecosystem's package manager for each
> dependency's releases, or deps.dev where none runs, beside GitHub's
> releases and a timber channel, and reports every newer release with its
> level and notes; its Boomdrive plugin's `headwater capture` reads each
> checkout of the drive its configuration names, and prints one capture per
> release, offered in `offered_to` to each repository that takes it, with
> the move its ecosystem spells and each step that a host takes by hand,
> which the notes of any release since the pin name under `Moving a host`,
> else `none`, or `unread` where some notes could not be read. Beside that
> adapter, the plugin carries the kind `headwater/bump`, whose
> `headwater bump` moves each release a launch names, as the checkout
> spells its move, and commits it, or, with nothing left to do, ends with
> nothing submitted and no agent, and the default rules a drive's policy
> takes, by which a patch or a minor from a timber channel, or one that
> fixes an advisory, starts its bump at once, any other patch or minor is
> gathered once a day, and every other release goes to a person. A release
> on a timber channel is a major one where timber says that a version since
> the pin holds a breaking change, and its report and its capture give the
> line that says what broke; one that says nothing is judged by its number.
> A release past a version that timber could not read is held back: no bump
> starts for it, and it goes to a person with the reason and two ways out,
> at once where it fixes an advisory, else after a day, once for each
> version. In the first hour after a channel moved to a version, a release
> of which a file that a move would name is not there yet is not offered,
> and its package fails, so that the run is made again.
> The adapter names timber as its trigger, so a channel's move runs it at
> once on a host whose millpond runs sources for timber's events, and on its
> schedule elsewhere; the run waits for that move, and one that timber could
> not answer in time is run again. OSV is its advisory lookup: it is asked about every pin of each
> npm, PyPI, Cargo, Go, Maven, NuGet and RubyGems identity, and reports
> each dependency an advisory names as affected. It is asked about each newer
> release of such a dependency too, so a release names only the advisories
> that it fixes. Every
> other identity, each flake input among them, is known to no advisory
> lookup, and advisories OSV could not give are unread, never not affected.
> A run asks only the tiers that are due by their cadence, and timber about
> each package on a timber channel, which has no cadence; it reports every
> other tier from the answers it holds, with their times, and keeps its held
> state in its store for the drive, `stores/headwater_<drive>/` of
> `~/.local/state/headwater`, shared by every checkout of the repository on
> every host of the drive, and each release's notes in
> `~/.local/share/headwater/notes/` on the host that read them. The other
> lookups are still to build.
> The [roadmap](https://headwater.boomdrive.dev/roadmap/) orders the
> work.

```sh
headwater scan --repo ~/Code/boomdrive        # for a person
headwater scan --json                          # the one form a program reads
headwater ack pkg:npm/lodash@4.17.21 --dismiss # a person's word on one release: --dismiss, --skip or --withdraw
headwater scan --disregard-acknowledgements    # the report the pins alone decide
headwater capture --raw-dir "$(mktemp -d)"     # millpond's adapter: a capture per release, offered to each repository of the drive that takes it
headwater adapter --into ~/.config/millpond/headwater # that adapter written onto this computer, naming this program by its full path
headwater bump params.json                     # the kind headwater/bump's move: a commit per dependency
headwater check                                # each pin held to its dependency channel: exit 0, 1, or 2 on a refused input
headwater check --base origin/main             # the same, where a pin that the revision holds already fails nothing
```

## What it does

- **Reads declarations** a repository already has: a Nix flake, a devenv
  lock, npm, Python, Cargo, Go, mise, GitHub Actions, container images, and
  a watch list for tools no manifest names. A tool's file that a flake or
  devenv takes by a `flake = false` input is a pin of the tool
  `pkg:github/<owner>/<repo>` at the version its tag spells, one
  dependency with the tool's input on GitHub. Its address is a GitHub
  release's, `https://github.com/<owner>/<repo>/releases/download/<tag>/<file>`,
  or timber's registry's, `https://<registry>/<owner>/<repo>/<tag>/<repo>-…`;
  a file of one component of a repository reads where the `[[timber]]` entry
  that names the repository names that `component`.
- **Asks each package manager first**, read-only from the checkout in the
  asker's environment, so private registries answer too: `npm view`,
  `go list -m -versions`, `mise ls-remote`, and the configured registry's
  index for Python and Cargo. GitHub answers for tools no package manager
  names, deps.dev and ecosyste.ms where none runs, and OSV for advisories.
  A registry or a lookup learns the identities and versions asked about,
  and nothing else of the repository.
- **Marks each release inside or outside the declared range.** Inside, only
  the lockfile moves; outside, the manifest does, as a major release needs.
  Both are reported, so a major release is never hidden.
- **Reports upstream's words whole.** Notes arrive as upstream wrote them, and
  no model reads them inside headwater. Advisories stand apart from notes.
- **Gives a brief for each release**, naming the ecosystem's own command for
  the move (`npm update`, `uv lock --upgrade-package`, `cargo update -p`,
  `go get`, `mise use`, and for a flake input pinned at a tag, an edit of the
  input's ref, or of an archive's tag, in `flake.nix`, then
  `nix flake lock`), which whoever makes the change runs; headwater never
  does.
- **Scans what matters most more often.** A repository names tiers of its
  dependencies, each with a cadence; a scan reaches the sources of the tiers
  that are due. A package on a timber channel has no cadence: each scan asks
  timber for it, and writes only an answer that changed.
- **Holds each pin to its dependency channel.** `.config/headwater.toml`
  names a timber channel or a branch for each producer of the family, and
  `headwater check`, a required check of a consumer's main gate, refuses a
  pin its channel never held. A declaration it cannot read fails the
  check where its address names a repository the binding names, or where
  it gives no address the check can parse; any other, as a third party's
  tarball, is listed outside the check's scope and fails nothing. With
  `--base <revision>`, the head that a change is merged into, a refused or
  unreached pin that the revision holds at the same version is named and
  fails nothing, so a repository whose main holds such a pin can require the
  check. A change of the settings that moves a pin's channel, or takes the
  pin's producer out, makes the pin a new one, and the check names it. With
  `--onto <branch>`, the branch that the change lands on, a bolt's channel in
  the settings is refused where that is the default branch. A
  dependency on a branch is pinned at the commit its locks record; a scan
  offers it the branch's head, and `headwater bump` moves it there. Where
  the channel is a timber channel, the bump moves the pin to the version its
  launch names, though the channel is at a newer one, and never back; it
  leaves out a version the channel moved back from or never held; and it
  names each step by hand that the notes of any version published since the
  pin, up to that one, ask for. A bump in conflict with its base is made
  again by its own script, which takes the base's copy of each file that it
  moved and moves each dependency again. Where each release in the
  parameters names one `folder`, such as `playgrounds/next`, the bump goes by
  the pins and the settings of that folder alone, and changes no tracked file
  outside it. It moves a flake input pinned at a tag to
  the tag of the version, and a tool's archive inputs with it, by one
  command and in one commit, a version in a file's name with its tag. While
  a file of the version is not there yet, in the first hour after the channel
  moved, it moves none of them and has nothing left to do. The commit is a `chore(deps)`, unless the
  entry that names the channel gives another type, `commit = "fix"` or
  `commit = "feat"`, as one does for a tool that the repository carries to
  others.
- **Says which packages a repository takes.** `.config/headwater.toml`'s
  `[updates] ignore` names the packages the repository takes no update
  of, a Package URL without a version outright or a prefix ending in `/`,
  as `ignore = ["pkg:npm/left-pad", "pkg:github/acme/"]`. A scan still
  reports every release of each, marked `ignored`, since the pin alone
  decides what is new.
- **Keeps its state in its store for the drive**, outside the repository's
  content and its git directory, shared by every checkout of a repository
  on every host of the drive, and synced through Boomdrive's cloud while an
  account's `host.toml` names the drive and lists `headwater` among its
  `stores`. A scan takes its drive from `--drive`, else `HEADWATER_DRIVE`,
  else `local`.

One core answers four surfaces the same way: a command line, a Claude Code
plugin, a herdr plugin with a sidebar of unread releases and a key that hands
a release to an agent in its own worktree, and a Boomdrive plugin whose adapter
hands each release to [millpond](https://github.com/agentplot/millpond), the
inbox.

## Install

Each version's [release on GitHub](https://github.com/boomdrivedev/headwater/releases)
holds the program as one file for each system: `headwater-aarch64-darwin.tar.gz`
for a Mac with Apple silicon, and `headwater-x86_64-linux.tar.gz` and
`headwater-aarch64-linux.tar.gz` for Linux, which need no library of the
machine's. Unpack the one for your system into a folder on your `PATH`:

```sh
curl -fsSL https://github.com/boomdrivedev/headwater/releases/latest/download/headwater-aarch64-darwin.tar.gz |
  tar -xz -C ~/.local/bin
headwater --version
```

## Design

- [The design book](https://agentplot.github.io/blueprints/headwater/)
- [The statement of invariants](https://github.com/agentplot/blueprints/blob/main/design/headwater/requirements.md)
  in agentplot/blueprints, which this repository cites by clause number
- [The site](https://headwater.boomdrive.dev), built from `site/`

headwater is one of a family: millpond keeps the inbox, eddy lists recorded
meetings, [sluice](https://github.com/agentplot/sluice) lands each change, and
[Boomdrive](https://github.com/agentplot/boomdrive-web) runs the teams that make
them. Its first user is swancloud, a NixOS fleet whose watch list names the
tools it pins.

## License

headwater is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)). The gate reads the license of each
crate that headwater's build takes, and fails one that would bind
headwater's (`deny.toml`).
