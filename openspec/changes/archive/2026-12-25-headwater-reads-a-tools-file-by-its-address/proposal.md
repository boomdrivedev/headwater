# Proposal

## Why

A Nix flake can take a tool's program as a file of the tool's release, so
that nobody who uses the flake compiles it. headwater reads such a file only
on timber's registry. One on the tool's GitHub release is unread: no scan
offers its next version, no check holds it, and no bump moves it
(`a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names@af7c4a062677`).

A dependency channel also moves a few minutes before the version's files are
there. A bump made in that time fails on a missing file and goes to an agent,
for a wait that ends by itself.

## What Changes

- A file at `https://github.com/<owner>/<repo>/releases/download/<tag>/<file>`
  is a pin of the tool, as one on timber's registry is. It has the tool's
  dependency channel, is held to it by `headwater check`, and moves with the
  tool's source.
- `devenv.lock` and `devenv.yaml` are read in the same way.
- Where a file's name holds the version, the move writes the new version
  there too.
- A flake's inputs of one tool move by one command, which runs
  `nix flake lock` once. A tool of four inputs runs it four times today.
- In the first hour after a timber channel moved to a version, headwater
  asks whether each file that the move would name is there, by GET, and
  reads no body.
- While a file is not there, a run of `headwater capture` offers the release
  to no repository and fails the package, so that its source runs again
  within minutes. The next run that finds the files offers it, and its bump
  moves the pins.
- A bump that meets a missing file changes no line, says which file, and
  ends with exit 4, as one with nothing left to do: no error, and no agent.
- A scan names each missing file of a newer release.

It holds for any project's flake. A tool that no `[[timber]]` entry names is
read and reported, and stays unchecked and unmoved, as its source is today.

## New names

| name | where | what it is |
|---|---|---|
| `missing_files` | a newer release in the scan's JSON | each file of the release that was not shown to be there, with its `address` and the `reason` |

## Out of scope

- A bump of a flake input whose tool has no dependency channel. Nothing
  attests its tag, so the bump names it not moved, as today (record 0023).
  It waits on no later change.
- A file on any other host, or at an address of another form, such as a
  source archive of GitHub. The accepted decision leaves it unread.
- Reading the registry's address by timber's own code. It waits on timber
  giving that code, as record 0022 says.
- A file of a repository that GitHub gives only with a sign-in. headwater
  asks with none, so such a file counts as not there for the first hour, and
  the lock, which uses Nix's own sign-in, decides after it.

Nothing that the request names is left out.

## Capabilities

### New Capabilities

- `release-files`: whether the file that an archive input would name at a
  newer version is there yet: which address is asked for, how, and when.

### Modified Capabilities

- `nix-flake-description`: a file of a GitHub release is an archive input, a
  file's name moves with its version, and the inputs of one tool move by one
  command.
- `devenv-description`: an archive input is read and moved.
- `release-bumps`: a file that is not there yet moves nothing, and a tool's
  inputs move by one command.
- `release-captures`: a release is offered once its files are there.
- `scan-report`: a newer release names each file that is not there yet.
- `command-line`: the text for a person gives them.
- `bump-kind`: the agent of `carry` leaves such a dependency alone.
- `pin-check`: a file of a GitHub release is held to its tool's channel.

## Impact

- `crates/headwater-core`: `flake.rs`, `devenv.rs`, `moves.rs`, `seams.rs`,
  `report.rs`, `drive.rs`, and a new `release_files.rs`.
- `crates/headwater-lookups`: `seams.rs`, `timber.rs`, and a new
  `release_files.rs`. No new dependency.
- `crates/headwater-command`: `scan.rs`, `render.rs`, `command.rs`, and a new `bump.rs`.
- `plugins/boomdrive`: `bump.rs`, `lib.rs` and the prompt
  `kinds/bump@2/prompts/carry.md`. The kind's statechart, its version and
  the default rules do not change.
- The store's events and tables do not change.
- headwater asks two more addresses of the network: a file on `github.com`,
  with the hosts that it redirects to, and a file on the registry that the
  checkout's own lock names.
- A record in `docs/adr/`, the site's pages, the README and CLAUDE.md.
