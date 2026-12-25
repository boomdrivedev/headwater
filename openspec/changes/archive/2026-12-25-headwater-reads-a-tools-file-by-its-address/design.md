# Design

## Context

See proposal.md for why. What stands today:

- `flake::Archive::of` reads the last four parts of an address,
  `/<owner>/<repo>/<tag>/<file>`. On a GitHub release those are
  `releases/download/<tag>/<file>` after a wrong repository, so
  `NixLock::archive` leaves the input unread. `NixLock::archives` is false
  for devenv's lock.
- `bump::spelled` lists one move for each declaration, and each move of a
  flake input ends in `nix flake lock`.
- The bump asks timber, plans, and then `bump::run` runs the moves. Where one
  fails, it restores the files and exits 1, which opens an agent.
- millpond lands a capture once by its key, and never again. A bump that
  ended with nothing submitted is not started a second time for that version.
- A run of the source that failed a package runs again after one minute, then
  after twice as long each time, up to its schedule
  (`a-channels-move-runs-each-source-that-reads-it-within-a-minute@0d5dd99c7773`).
- timber dates a channel's head by the move that brought it there, and
  headwater keeps that as the release's `date`.

Measured for this design, with nix 2.35.2 and a flake of four
`flake = false` archives on a local server: after an edit of all four lines,
one `nix flake lock` updated the four inputs with one GET of each file, in
3.4 seconds. With one of the files answering 404, it failed and left
`flake.lock` as it was, byte for byte.

## Goals / Non-Goals

**Goals:** both addresses are read by one rule each; a tool's source and
files move together or not at all; the minutes between a channel's move and
its files cost no agent and lose no version.

**Non-Goals:** a wait inside a bump; a new event or table of the store; a
change of millpond, flume or timber.

## Decisions

### D1. Two forms of address, told apart by the host

`Archive::of` reads an `https` address with no query or fragment.

- On `github.com`, the form is
  `/<owner>/<repo>/releases/download/<tag>/<file>` and no other. `<file>` has
  any name.
- On any other host, it is `/<root…>/<owner>/<repo>/<tag>/<file>`, and
  `<file>` begins with `<repo>-` or `<component>-`, as record 0022 has it. So
  `registry.timber.dev/<account>/<drive>/<owner>/<repository>/<version>/<file>`
  reads, and another drive's registry too.

`<tag>` is read by `TagScheme::of_ref` in both. On GitHub, a tag with the
prefix `v` or none is the repository's own. Any other prefix names a
component: the prefix without its last `v`, and then without the `-`, `_`,
`.` or `@` that ends it. The address reads only where the `[[timber]]` entry
that names the repository closest names that component (`Config::timber_for`),
since the timber lookup finds the channel by the same name.

An archive's `tail`, by which its claims are found, is its address from
`/<owner>/<repo>/` on.

`NixLock::archives` goes, so both locks read both forms, and
`devenv::read` takes the binding.

- Not taken: any component's tag on GitHub reads as the repository's. A file
  of one component would be held to another's channel.

### D2. The file's name moves with the tag

`Archive::at(tag)` gives the archive at another tag: the tag replaced, and
each place in the file's name that holds the old version given the new one. A
place counts where no digit stands on either side, and no `.` with a digit
past it. Where the name changes, the edit goes from `<tag>/<file>` to the new
`<tag>/<file>`, through `edit_and_relock` as it stands. Where it does not,
the edit is of the tag alone, so today's moves keep their text.

The name then stands in a command. One with a character outside ASCII
letters, digits and `. _ + ~ % @ -` spells no move, and the bump names it.

- Not taken: the version replaced anywhere on the line. A line can hold
  another tool's number.

### D3. One command for a flake's inputs at a tag

`moves::describe_moves` gives the moves of a whole dependency. It asks
`describe_move` for each declaration, in order, and joins the flake's inputs
that are pinned at a tag: one `sed` with every edit, kept in order and never
made one where two are alike, then one `nix flake lock`. Two inputs on one
line need two like edits, since each `sed` expression changes the first place
it finds. The bump and the capture's fact `move` both use it, so they agree.
`describe_move` still spells one declaration's move, which the words of a
held-back release give.

So a tool of four inputs runs `nix flake lock` once in place of four times,
and its files are locked together or not at all.

This departs from one part of the body of
`a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names@af7c4a062677`:
its option 6 and its last consequence, four runs for four inputs. Its
statement holds, and so do its two reasons: describe-move spells one
declaration's move, and the lock fetches only what changed. The body is
amended in Boom by the claim's owner, not by this change.

- Not taken: one command for devenv's inputs. `devenv update` takes one name,
  and with none it updates every input.

### D4. Asked in the first hour alone

`release_files` in the core says what to ask, and asks nothing itself: for a
dependency, a version, its tag and the time the channel moved there, the
distinct addresses of `Archive::at` where the time is less than an hour ago,
and none otherwise. The clock is given to it.

The hour bounds the wait. The source's runs come at 1, 3, 7, 15, 31 and 63
minutes, so a version whose file never comes is offered at about an hour, its
bump fails in `nix flake lock`, and an agent looks. A pin that is far behind
costs no request.

- Not taken: no bound. A file that a tool stopped making would hold its
  versions back for good, with only a failed run to say so.
- Not taken: a day, as for a version that timber cannot read. The files come
  in minutes, and a day would hide a broken release.

### D5. GET, and no body

`seams::Http` gains `status`, a GET that follows redirects and gives the
last status. `HostHttp` drops the response with its body unread, which closes
the connection. It sends no `Range`: an empty file would answer 416, and a
server may ignore it. It has the thirty seconds of every other try, and eight
are asked at once (`at_once`). `headwater_lookups::release_files` turns the
status into there, not there (404) or not known, with why.

- Not taken: HEAD. The registry answers it with 404 for a file that is there.
- Not taken: `Http::get`. It reads up to 64 MiB of a body.

### D6. The capture waits for the files

This is what makes the next try happen. A version is captured once, so a bump
that found no file and ended quietly would be the last for that version.

`scan::report` asks for the files of the release that the timber lookup lists
as newer than the pin, and the report gives those not shown to be there as
`missing_files` of the release. `headwater_boomdrive::run` offers no release
while a repository that takes it has one, and fails the package once for each
such repository. It holds the release back from every repository, since the
one key would land for the first and never come again for the other.

Here a file that could not be asked for counts as missing: the next run is a
minute away. Nothing is written to the store, since the next run asks again.

- Not taken: the bump waits for the file. It would hold a place and its
  resources for minutes.
- Not taken: a new exit that the kind takes back to `move`. Flume would start
  it again at once, and its failures are bounded.
- Not taken: the release made unread, as one that timber cannot read. Its
  day-long wait and its words to a person are for another case.

### D7. The bump looks once more, and ends quietly

A bump can still meet a missing file: one that a person launched, or one of a
source that knows no files. `bump::plan` stays pure. `Planned` gains the
addresses to ask for, by D4, from when the channel moved to the version, which
`ChannelHeld` and `Head` give beside `moves`. `headwater::bump` asks for them
and gives the answers to the plan, before any move runs. A 404 turns the move
into `Verdict::NotYet`, one more case of `Planned::nothing_left`, so the
dependency ends as `End::Out`, holds back no other, and gives exit 4 where
nothing else is to do. Record 0026's three cases become four.

A file that could not be asked for does not stop the bump: the lock is the
better judge, and a quiet end for a network fault would lose the version.

The asking moves from `command.rs` to `crates/headwater-command/src/bump.rs`, with its
lookups given to it, so that a test gives recorded answers.

`prompts/carry.md` tells its agent to leave such a dependency alone, as it
does each other with nothing left to do. The kind stays at version 2.

- Not taken: exit 1. It opens an agent that can only wait.

## Risks / Trade-offs

- A file on GitHub that was unread is now a dependency → a tool with no
  channel is offered from GitHub's releases, and its bump names it not moved,
  as its source's does today. `[updates] ignore` leaves it out.
- A security fix waits for its files too → no move could lock it sooner.
- One repository's missing file holds a release back from the drive's others
  → for an hour at most, and it then lands once for all of them.
- A drive with no triggers runs its source on its schedule alone → its next
  try is that far away.
- A file that answers 200 to the capture and 404 to the bump a moment later
  ends that bump quietly, and no later run offers the version → a person
  launches the bump again, or the next version moves the pin.

## Migration Plan

No store, event, rule or setting changes. A host on an older headwater leaves
the files unread, as today. To go back, take the older version.

## Open Questions

None.
