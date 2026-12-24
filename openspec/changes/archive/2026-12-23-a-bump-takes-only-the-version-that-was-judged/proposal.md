# Proposal

## Why

A drive's rules judge one version: its level, its advisories, its soak
and its steps by hand. On a timber channel, the bump they start moves
the pin to the channel's head as it runs. So a bump that a minor started
can merge a major that nobody was asked about. The accepted decision
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@1318b128211e`
holds a bump to the version that its launch names.

headwater also reads timber's status page, which gives the same silence
for notes that a version does not have and for notes that nobody
recorded. An update lands with no agent only where no version asks for a
step by hand
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand@8acdfc136259`),
so headwater must know which notes it read. timber's `versions` question
says so.

## What Changes

- **A bump moves to the version its launch names.** On a timber channel,
  a pin moves to the newest version that the launch names, and never past
  it. It is so for a bump that starts at once and for the daily one. A
  newer version on the channel has a capture of its own.
- **A version that the channel moved back from is left out**, until the
  channel takes it again. So is one that the channel never held
  (`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate@dc3412d0334d`).
- **No move passes the version.** Where a move leaves any package's pin
  newer than the version named, that package is not moved.
- **The agents hold to it too.** The prompts of `carry` and `fix` say
  that no pin goes past the version that was judged.
- **headwater asks timber's `versions` question**, on the socket of
  timber's serving process, for each package on a timber channel. A scan,
  a capture, a check and a bump all ask it. The question names a drive,
  so `headwater check` and `headwater bump` take `--drive`, and a command
  that names none asks about the drive that keeps the checkout's
  repository.
- **Notes are read, absent or unreadable.** headwater says that no step
  by hand is asked only where it read each version's notes, an empty text
  among them. Absent and unreadable notes are both unread, and the bump's
  agent looks.
- **The bump reads its commit back.** Where a git hook of the repository
  changed a file, the bump's output says which.
- **The test of the default rules takes its words from the code that
  writes them**, so a new word fails it.
- **BREAKING**: headwater needs a timber that answers the question,
  protocol 8 or later. With an older one, each package on a timber channel
  is unread, and the words say to update timber. `HEADWATER_TIMBER_ADDRESS`
  is gone, since headwater asks no address.

What works already and stays: a package on no channel moves to the newest
version that its launch names, and a package on a branch moves only to
the branch's head.

Out of scope:

- **When a bump ends with nothing to do**, by
  `a-bump-with-nothing-left-to-do-ends-by-itself`. The exits stand here.
- **The second run after a conflict**, by
  `a-bump-in-conflict-is-made-again-by-its-own-script`.
- **timber's word of a break, and the number of an event in the
  question**, by `headwater-takes-a-breaking-version-as-a-major-one`.
- **The cause of a version and the trailers of a bump's commit.** No
  cause is read and no trailer is written. It waits on a later change.
- **A repository that the drive follows.** timber answers for the drive's
  own repositories today. It waits on timber
  (`timber-answers-for-a-followed-repository-as-for-the-drives-own@9e6353495091`).
- **The drive whose store holds a scan's state.** It stays the drive that
  the command names, else `local`. It waits on the change that takes
  `headwater-takes-the-named-drive-else-its-repositorys-else-the-default@da464b194e79`
  for the store.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-bumps`: the version that a bump moves to, what it leaves out,
  the notes it reads for steps, and what it says of its commit.
- `timber-lookup`: the question asked, the drive it names, the three
  answers of notes, and a channel that nothing has moved.
- `bump-kind`: no agent moves a pin past the version that was judged.
- `default-rules`: the test covers each word that a capture can give.

## Impact

- `plugins/boomdrive`: `src/bump.rs`, both prompts of `kinds/bump@1`, and
  `tests/rules.rs`. `rules.toml` and `kind.toml` stand as they are.
- `crates/headwater-lookups`: `timber.rs`, `channels.rs` and their
  recorded answers.
- `crates/headwater-core`: `seams.rs` and one function of `report.rs`.
- `crates/headwater-store`: `open.rs` gains the drive that timber is asked
  about, through weir's reading at the revision pinned today.
- `crates/headwater`: `main.rs`, `scan.rs`, `capture.rs`, `check.rs`.
- Two records in `docs/adr/`, the site's how-it-works and how-it-fits
  pages, the README and CLAUDE.md.
- Beside it, the first published timber that answers the question. None
  is published on 2026-12-23; the design names what to look for.
- No new event, no change of the store's schema and no new dependency.
