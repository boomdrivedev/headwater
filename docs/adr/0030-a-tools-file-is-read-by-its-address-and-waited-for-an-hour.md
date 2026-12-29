---
number: 30
title: A tool's file is read by its address, and waited for an hour
status: proposed
date: 2026-12-25
decision-makers:
- the change headwater-reads-a-tools-file-by-its-address's design
- its apply stage, which wrote it into `headwater_core::flake`,
  `headwater_core::release_files`, the scan, the capture and the bump
---

# A tool's file is read by its address, and waited for an hour

Status: proposed, until the user has seen it as a record. Two accepted
decisions bind D1 and D2:
`a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names@af7c4a062677`,
by which an archive's address says the tool and its version, and
`the-flakes-set-is-each-tool-at-a-release-tag@0856f5829430`. The accepted
decision `a-channels-move-runs-each-source-that-reads-it-within-a-minute@0d5dd99c7773`
gives the runs that D6 relies on. The rest is the change's design's own, so
cheap to change. Nothing here is proposed to Boom.

It replaces three parts of record 0022: that a GitHub release's file is
unread, that devenv's archives are unread, and that each input is locked by a
command of its own. It adds a fourth case to the three of record 0026's D1.

## Context and problem statement

A flake can take a tool as a file of the tool's GitHub release, and
headwater read such an input as nothing, so no bump moved it. The file's name
can hold the version, which an edit of the tag alone leaves behind. And a
timber channel moves to a version a few minutes before the version's files
are there, so a bump started at that move fails in `nix flake lock`, and an
agent opens that can only wait.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. Two forms of address, told apart by the host

`Archive::of` reads an `https` address with no query or fragment. On
`github.com` it is `/<owner>/<repo>/releases/download/<tag>/<file>`, the file
of any name. On any other host it is `/<root…>/<owner>/<repo>/<tag>/<file>`,
the file named for the repository or its component, as record 0022 has it.
Both locks, `flake.lock` and `devenv.lock`, read both forms.

On GitHub, a tag with the prefix `v` or none is the repository's own. Any
other prefix names a component, and the address reads only where the
`[[timber]]` entry that names the repository names that component.

- Not taken: any component's tag on GitHub read as the repository's. A file
  of one component would be held to another's channel.

### D2. The file's name moves with the tag

`Archive::at` gives the archive at another tag. Each place in the file's name
that holds the old version takes the new one, where no digit stands on either
side of it and no `.` with a digit past it. A name with a character that a
command cannot hold spells no move, and the bump names it.

- Not taken: the version replaced anywhere on the line. A line can hold
  another tool's number.

### D3. One command for a flake's inputs at a tag

`moves::describe_moves` joins the moves of a dependency's flake inputs that
are pinned at a tag: one `sed` with every edit, then one `nix flake lock`.
The bump and the capture's fact `move` both use it. A tool's files are locked
together or not at all, and Nix runs once.

- Not taken: one command for devenv's inputs. `devenv update` takes one name,
  and with none it updates every input.

### D4. Asked in the first hour alone

`headwater_core::release_files` says which files to ask for: each distinct
address of `Archive::at`, where the channel moved to the version less than an
hour ago. A version whose file never comes is offered after the hour, its
bump fails in the lock, and an agent looks.

- Not taken: no bound. A file that a tool stopped making would hold its
  versions back for good.
- Not taken: a day, as for a version that timber cannot read. The files come
  in minutes, and a day would hide a broken release.

### D5. GET, and no body

`Http::status` is a GET that follows redirects and gives the last status, the
body unread. 200 to 299 is there, 404 is not there, and anything else is not
known, with why.

- Not taken: HEAD. timber's registry answers it with 404 for a file that is
  there.
- Not taken: `Http::get`. It reads up to 64 MiB of a body.

### D6. The capture waits for the files

The scan gives each file not shown to be there as `missing_files` of its
release. While a repository that takes the release has one, the capture
offers the release to no repository and fails the package, so that millpond
runs the source again within minutes. One key lands once, so a release
offered to the others would never come to the one that waits. A file that
could not be asked for counts as missing here: the next run is near.

- Not taken: the bump waits for the file. It would hold a place and its
  resources for minutes.
- Not taken: the release made unread, as one that timber cannot read. Its
  day-long wait and its words to a person are for another case.

### D7. The bump looks once more, and ends quietly

The bump asks for the files before any move runs. Where one answers 404, the
verdict is `NotYet`, the fourth case of `Planned::nothing_left`: none of the
tool's inputs moves, no other dependency is held back, and the bump exits 4
where nothing else is to do. A file that could not be asked for stops
nothing, since the lock is the better judge.

- Not taken: exit 1. It opens an agent that can only wait.

### Consequences

- Good: a tool taken by a file moves as its source does, on its own channel.
- Good: a bump started before a tool's files are there costs no agent.
- Bad: one repository's missing file holds a release back from the drive's
  others, for an hour at most.
- Bad: a file that answers 200 to the capture and 404 to the bump a moment
  later ends that bump quietly, and no later run offers the version. A person
  launches the bump again, or the next version moves the pin.
- Bad: a tool with no channel, taken by a file on GitHub, is now offered from
  GitHub's releases, and its bump names it not moved. `[updates] ignore`
  leaves it out.
