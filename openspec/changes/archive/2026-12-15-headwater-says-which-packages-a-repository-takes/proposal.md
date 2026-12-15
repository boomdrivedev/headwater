## Why

A drive has one inbox, which takes each release once, and the drive's
rules run a release's work in each repository that takes it. So the
capture of a release must say which repositories take it. Today
`headwater capture` reads one checkout, and a repository has no way to
say it takes no update of a package. The accepted decision
`a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when@1d73eb509de9`
gives each repository's `.config/headwater.toml` an `[updates] ignore`,
and the invariant
`a-releases-capture-names-each-repository-that-takes-it@7daf5dab4c01`
has the adapter print one capture for each release, stating in
`offered_to` each repository of the drive that takes it and uses an
older version of it (C.7, section 9).

## What Changes

- **`[updates] ignore`.** `.config/headwater.toml` takes an `[updates]`
  table whose `ignore` names the identities the repository takes no
  update of: a Package URL without a version names one outright, and an
  entry ending in `/` names each identity it begins. An entry that is
  neither is refused, as every other misnaming is.
- **A scan still reports an ignored dependency.** The pin alone decides
  what is new (9), so `headwater scan` reports every release of a
  dependency that `ignore` names, and marks the dependency `ignored`
  in the JSON form and in the text.
- **A capture run reads each checkout of the drive its configuration
  names.** `headwater capture` reads every checkout that `--repo` names,
  each flag one, else the configuration's `repositories`, else its
  `repository`, else the current directory. Each is scanned as its own
  repository of the drive, and its held state is kept as before. A
  checkout that names no repository, or a second checkout of a
  repository the run already read, is a failure of the completion.
- **One capture for each release, offered to each repository that
  takes it.** A run offers one capture for each release newer than the
  pin of any repository it read. Its fact `offered_to` names each
  repository whose report holds the release as newer and whose `ignore`
  does not name its identity, in the order read. A release that no
  repository takes is captured with no `offered_to`, since weir refuses
  a fact of no values.
- **The facts of a release several repositories use.** Where more than
  one repository uses an older version, the capture states the facts of
  the one whose pin is oldest among those it is offered to, else among
  those that use an older version: its pin, its level against that pin
  and the steps by hand since it. Its `advisories` are those naming the
  pin of any of them.
- **The raw material and the excerpt name each repository.** A
  capture's raw material gains `repositories.json`, each repository
  that uses an older version with its pin and the release's level,
  advisories, steps and moves against it. The excerpt says what each
  repository pins, and argues with each declaration's place named under
  its repository.
- **BREAKING** for a reader of the capture: the excerpt's assertion
  names each repository's pin where it said "the repository pins", its
  places name their repository first, and each failure of a
  repository's report names the repository in its `why`.

Out of scope, each waiting on a later change:

- Reading the drive's repositories from `host.toml`, its
  `registered_repositories` for an account's drive and its `[[drives]]`
  `repositories` for the host's own, waits on a claim that says where a
  host's clone of each registered repository lies for every tool to
  read, and on weir's attachment crate reading the host's own drives'
  repositories. Until then the adapter's configuration names the
  drive's checkouts.
- headwater's default rules name `repository = "<repository>"`, since
  weir at headwater's pin refuses a rule with a kind and no repository.
  A rule that names no repository, run in each repository a release is
  offered to (weir 131, millpond 134), waits on weir's change that
  builds it and on headwater's pin of weir moving to it.
- One run asks each repository's lookups apart, as a scan of each does.
  Sharing one answer among the run's repositories waits on a later
  change, should a drive's runs prove too slow.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tiers-declaration`: `[updates] ignore` names the identities the
  repository takes no update of, outright or by a prefix ending in `/`,
  and an entry that is neither refuses the file.
- `scan-report`: a dependency that `ignore` names is reported whole,
  marked `ignored`.
- `command-line`: the text marks a dependency the repository takes no
  update of.
- `release-captures`: the adapter's configuration names the drive's
  checkouts; a run reads each and offers one capture for each release
  newer than any repository's pin, with `offered_to`, the facts of the
  oldest pin among the repositories it is offered to, each repository
  in its raw material and excerpt, and each failure naming its
  repository.

## Impact

- `crates/headwater-core`: `config.rs` reads `[updates] ignore`;
  `report.rs` marks a dependency `ignored`; a new `drive.rs` gives each
  release of the drive's repositories' reports once, with `offered_to`
  and the facts stated for the repositories it is offered to.
- `crates/headwater`: `headwater capture` reads each checkout its
  configuration names, in a new `capture.rs`; `render.rs` marks an
  ignored dependency.
- `plugins/boomdrive`: `run` builds each capture from the core's drive
  releases; `config.schema.json` admits `repositories`.
- The report's JSON form gains the field `ignored` for each dependency.
- The capture's raw material gains `repositories.json`, and its facts
  gain `offered_to`.
- Docs: a record in `docs/adr/` for each decision of the design, each
  proposed to Boom; the README, CLAUDE.md, and the site's how-it-works
  and how-it-fits pages.
