## Context

See proposal.md for why. What the design rests on:

- **The binding.** `Config::dependency_channel` gives an identity its
  dependency channel, `Timber { channel, component }` or
  `Git { branch }` (record 0009). `headwater::scan::lookups_for` asks
  no release lookup about a dependency on a branch today (record 0013).
- **Pins.** `Declaration.pin` is a version or unknown with why, and
  `Declaration.revision` is the commit the lock records, which
  `flake.rs` and `cargo.rs` fill. `Dependency::pin` is the oldest of
  its declarations' pins by `Dependency::rules`. `report.rs`, `held.rs`
  and the bump read both. A flake input at a revision or a branch has
  an unknown pin, so the report gives it no newer release and the bump
  names it not moved.
- **The branch lookup.** `headwater_lookups::git::Branches` asks
  `gh api repos/<owner>/<name>/branches/<branch>` through the `Run` seam
  and reads `commit.sha` alone. GitHub's answer also carries
  `commit.commit.message` and `commit.commit.committer.date`. The check
  and the bump ask it through `headwater_lookups::channels`.
- **The flake description.** `flake.rs` reads `flake.lock`'s root
  inputs, with claims from `flake.nix`, and spells the move of an input
  at a tag as a `sed` edit of its claims and `nix flake lock` (record
  0005). `devenv.lock` has `flake.lock`'s form, and `devenv.yaml` gives
  each input's URL on a line, as weir gives
  `url: github:boomdrivedev/schemas/3713d313…`.
- **The bump.** `bump::plan` spells each move from the checkout.
  `bump::hold_to_heads` turns a move whose release is not the
  channel's head, a branch's head commit among them, into one not
  moved. `bump::run` holds the pin after the moves to the release by
  the dependency's rules.

## Goals / Non-Goals

**Goals:**

- One reading of a dependency's pin under the binding, used by the
  report, the held state and the bump alike. So the three never
  disagree about which commit a dependency on a branch is at.
- The order of a branch is the report's own logic, tested as units.
  The branch lookup is tested against recorded answers, and a few
  tests run the binary
  (`logic-is-tested-as-units-and-few-tests-run-the-binary`).
- The devenv description shares the flake description's reading and
  moves, so the two never spell one input two ways.

**Non-Goals:**

- No new seam. The branch lookup reaches GitHub through `Run`, as the
  check's does.
- No change to the check's judgement: it holds each declaration's
  revision already, and reads `devenv.lock` once the description reads
  it.
- No commit between the pin and the head is read.

## Decisions

### D1. A dependency on a branch is pinned at the commit its locks record

`Dependency::commit() -> Pin` gives the commit its declarations record.
It is known where each declaration records one and all are alike. It is
unknown, naming why, where a declaration records none or two differ.
`Reading::pin(&Dependency) -> Pin` and
`Reading::rules(&Dependency) -> Rules` give a dependency's pin and rules
under the binding. A dependency on a branch takes its commit and
`Rules::None`, under which two commits are the same where spelled alike
and undecided otherwise. Any other dependency takes `Dependency::pin`
and `Dependency::rules`. `report.rs`, `held.rs` and the bump read a pin
and rules through the reading alone. So a kept answer asked at another
commit no longer stands, and the tier is due again after a move.

Alternatives: a `Rules::Commit` that orders a branch's commits; not
taken, since no order of two commits holds without the branch, and
`Rules::None` already says what is alike. The oldest of two commits, as
two versions take the oldest; not taken, since two commits cannot be
ordered without asking GitHub, and the scan asks only the head. Give a
declaration's own pin the commit; not taken, since the declaration
cannot know its channel, and `pin` stays what the ecosystem says.

### D2. The branch lookup lists the head as the release lookup `branch`

`Branches::head` reads the head's commit, its committer date and its
message from the one `branches/<branch>` answer, as `Head { commit,
date, message }`. The check and the bump keep reading its commit.
`BranchReleases { branches, bound }` implements `ReleaseLookup` under
the name `branch`. `bound` is each identity the binding names a branch
for, as `Timber`'s is. It lists one `Listed` for each: version and tag
the commit in full, date the committer date, link
`https://github.com/<owner>/<name>/commit/<sha>`, `prerelease` false,
not withdrawn, and notes the message through the notes lookup `branch`.
An empty message gives `WroteNothing`. A branch GitHub cannot answer is
`Listing::Unreached` with the words `head` gives. `RELEASE_LOOKUPS`
gains `branch`, so a binding names it as it names the others.
`lookups_for` asks `branch` alone about a dependency on a branch while
it is bound, and none otherwise.

Alternatives: list each commit from the pin to the head; not taken,
since the bump moves only to the head and would refuse each other one,
and the lookup would need the pin. Bind the branch lookup by the
`[[git]]` entry alone; not taken, since a binding that names its
release lookups means those alone, as it does for timber.

### D3. A branch's head is the one release newer than its pin

`dependency_report` takes the dependency's pin and rules from the
reading, and whether its channel is a branch. On a branch with a known
pin, each listed release that is not the pin is newer, at level
undecided. The branch lookup lists the head alone, so the head is the
one release newer. Its `host_steps` span is the head alone, read from
its notes, as a timber channel's head alone is. Where the head is the
pin, `newer` is an empty list. Where the pin is unknown, `newer` is
null, as for any unknown pin. `held.rs` gives a kept listing back by
the same pin and rules, so a held head at another commit is given
back as undecided, and `dependency_report` decides it.

Alternatives: offer the head only where GitHub's comparison finds the
pin behind it; not taken, since a pin off the branch is the pin the
bump must bring back to the channel. Give the head as undecided; not
taken, since no capture is made of an undecided release, so nothing
would offer the head.

### D4. A pin on a branch moves to a commit by its claims or by its lock

`flake.rs` becomes the reading and moves of a Nix lock, given its
files, its profile and its lock command. `nix-flake` reads `flake.lock`
and `flake.nix` and locks with `nix flake lock`, or
`nix flake update <input>`. `devenv` reads `devenv.lock` and
`devenv.yaml` and locks with `devenv update <input>` alone.
`describe_move` of an input whose pin is not a tag, whose lock records
a revision, to a commit of forty hexadecimal digits: where the input
names a revision, the `says` text ends with it, so the move edits each
claim's line from that revision to the commit and locks; where it names
a ref or none, the move locks the one input anew. Any other version
spells no move for such an input. The tag move stays as it is.

Alternatives: `nix flake lock --override-input <input> github:…/<sha>`;
not taken, since the lock's original then differs from `flake.nix`,
and the next `nix flake lock` moves the input back. Edit a ref's
claims to the commit; not taken, since a consumer that names its
branch in the URL would lose it. Read the `rev` of the lock's
`original` for the revision to edit; not taken, since `says` already
holds it as written, as the tag move reads the ref.

### D5. The bump meets or moves a dependency on a branch by its commit

`bump::plan` takes each dependency's pin and rules from the reading.
On a branch, `verdict` meets a dependency whose commit is the release.
Otherwise it moves it by its declarations' moves to the release, with
no order asked, since `hold_to_heads` then holds the release to the
branch's head before anything runs. After the moves, `carry` reads the
checkout again and takes the pin through the reading. Under
`Rules::None`, only the same commit stands. Any other commit leaves
the dependency not moved, naming the commit its locks record and the
release, and `run` restores its tracked files as for any move that
falls short.

Alternatives: let a later head after the moves stand; not taken, since
the bump moves only to the head it asked, and the next scan offers the
later one. Move to the head the bump asks rather than the parameters'
release; not taken, since `hold_to_heads` already refuses a release
that is not the head, and the commit names the release the place was
launched for.

### D6. devenv is a dependency description of its own

`crates/headwater-core/src/devenv.rs` holds the profile `devenv` over
the shared Nix lock reading, and binds where the checkout tracks
`devenv.lock`. `reading::DESCRIPTIONS` names it after `nix-flake`, and
`moves.rs` sends its declarations to it.

Alternatives: read `devenv.lock` under `nix-flake`; not taken, since a
binding names each kind of file by its description, and the lock
command differs. Evaluate `devenv.yaml`; not taken, since a description
reads its lock alone and evaluates no Nix.

### D7. Where the parts sit

- `headwater_core::declaration`: `Dependency::commit`.
- `headwater_core::reading`: `Reading::pin`, `Reading::rules`,
  `Reading::on_branch`; `DESCRIPTIONS` with `devenv`.
- `headwater_core::config`: `RELEASE_LOOKUPS` with `branch`.
- `headwater_core::report`, `headwater_core::held`: the pin and rules
  read through the reading; the branch's order in `dependency_report`.
- `headwater_core::flake`: the shared Nix lock reading and moves, with
  the move to a commit; `headwater_core::devenv`: the profile.
- `headwater_lookups::git`: `Head`, and `BranchReleases` with the
  notes lookup `branch`.
- `headwater::scan`: `lookups_for` and `ask` with the branch lookup.
- `headwater_boomdrive::bump`: `plan`, `verdict` and `carry` through
  the reading.

## Risks / Trade-offs

- [The head's message alone stands for the steps by hand since the
  pin] → each commit of a schema set's branch is written by an
  installation, one commit on the last, and names a control-plane
  version, never a step. timber's head alone stands the same way, and
  the proposal names the later change that would read each commit.
- [The recorded `branches/stable` answer holds no `commit.commit`] →
  the task re-records it with the message and the committer date
  GitHub's answer carries, and the lookup reads an answer without them
  as no date and notes unread, never as an empty message.
- [`nix flake update <input>` needs Nix 2.19 or later, and
  `devenv update <input>` a devenv on the path] → a move that cannot
  start exits other than 0, and the bump names the dependency not
  moved with the output, as for any failed move.
- [A ref's head moves between the bump's ask and its lock] → D5
  refuses the commit reached, restores the files, and the next scan
  offers the later head.
- [headwater's own checkout now reads `devenv.lock`] → its inputs are
  dependencies like any other, and none is on a dependency channel
  until a binding names one.

## Migration Plan

Nothing is carried. A held state keeps no answer of the branch lookup
yet, so the first scan after the change asks it for each dependency on
a branch. A binding that names its `release_lookups` without `branch`
asks no release lookup about a dependency on a branch, as before.
