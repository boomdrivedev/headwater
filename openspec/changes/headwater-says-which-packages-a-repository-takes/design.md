## Context

See proposal.md for why. What the design rests on:

- **The file.** `headwater_core::config::Config` reads
  `.config/headwater.toml` with `deny_unknown_fields`, so a key it does
  not define refuses the file. Its tiers and its `[[timber]]` and
  `[[git]]` entries name identities outright, in `identities`, or by a
  prefix, in `prefixes`, each a string an identity begins with. The
  refusals are one table of cases,
  `crates/headwater-core/tests/cases/tiers-declaration/`.
- **The report.** `headwater_core::derive` makes one `Report` of one
  reading. Each `DependencyReport` holds the dependency's declarations,
  its pin, its tier, its advisories and `newer`, every release newer
  than the pin that its acknowledgements leave in. Each `ReleaseReport`
  holds its facts (71): the pin, the level against it, the advisories
  naming the dependency's pins, and the rest. `Report.held.repository`
  is the repository the checkout's `origin` names, where it names one
  (`headwater-names-a-repository-by-its-origins-owner-and-name`).
- **The capture.** `headwater capture` scans one checkout with
  `headwater::scan::scan` and hands its report to
  `headwater_boomdrive::run`, which turns each newer release into one
  offer and each unread declaration, unread dependency and undated
  release into a failure. Its key is `release/<label>/<version>` where
  the dependency's watch-list declaration gives a label. Its excerpt
  says "the repository pins" the pin, and argues with each
  declaration's location and claims. Its facts are the release's own,
  with `move`, `host-steps` and `upstream-` facts beside them.
- **weir's facts.** `weir_policy::Facts::stated` refuses a fact whose
  value is a list of no values, and spells a stated fact's name in
  lowercase letters, digits, `_` and `-`, so `offered_to` is one.
- **weir's rules.** At headwater's pin of weir a rule with a `kind`
  must name its `repository`, so headwater's default rules name
  `<repository>` for a drive's policy to fill.

## Goals / Non-Goals

**Goals:**

- One core function decides which repositories a release is offered to
  and which facts its capture states (33). The plugin builds its lines
  from what the core gives, as it does now.
- A scan of one checkout reports what it reported before, with each
  dependency marked `ignored` or not, so the report's form only gains a
  field (35).
- The logic over many repositories is the core's and tested as units,
  with one property test for the rule over every input; a few binary
  tests prove the command reads several checkouts
  (`logic-is-tested-as-units-and-few-tests-run-the-binary`,
  `a-rule-over-every-input-is-one-property-test`).

**Non-Goals:**

- No change to the store's schema or events: each repository's held
  state is kept as a scan of it keeps it.
- No change to `headwater check` or `headwater bump`: the bump moves
  what its parameters name, and millpond sends a place only the
  releases offered to its repository (millpond 134).
- No change to headwater's default rules, which keep `<repository>`
  until weir launches a kind with no repository (proposal, out of
  scope).

## Decisions

### D1. `[updates] ignore` is one list of identities and prefixes ending in `/`

`Config` gains `updates: Updates`, a table with `deny_unknown_fields`
and one key, `ignore: Vec<String>`. An entry ending in `/` is a prefix:
it must begin `pkg:`, then a type of letters, digits, `.`, `+` and `-`,
then `/`. Every other entry must be a Package URL without a version, as
`Identity::parse` reads one. Any other entry refuses the file, naming
the entry. `Config::ignores(&Identity) -> bool` is true where an entry,
spelled as `Identity::parse` spells it, equals the identity, or is a
prefix the identity begins with, as a tier's prefix is matched.

The statement gives the one key `ignore`, "outright or by a prefix"
(C.7), and the accepted decision's example is
`ignore = ["pkg:npm/left-pad"]`. A prefix ends where a namespace ends,
as every prefix the file's tiers and entries give does, such as
`pkg:github/boomdrivedev/`.

Alternatives: a trailing `*`, as Dependabot's `dependency-name`
spells a wildcard; not taken, since no other key of the file spells a
pattern, and `*` would read as a glob anywhere in the entry. Two keys,
`identities` and `prefixes`, as a tier has; not taken, since the
statement and the decision name `ignore` alone. Every entry a prefix;
not taken, since `pkg:npm/left-pad` would ignore `pkg:npm/left-pad-plus`.

### D2. A scan reports an ignored dependency whole and marks it

`DependencyReport` gains `ignored: bool`, from `Config::ignores`. The
dependency keeps its tier, its lookups, its advisories and every newer
release. The text adds `takes no update ([updates] ignore)` to the
dependency's line.

headwater reports every release newer than a pin, and the pin alone
decides what is new (9, I2). `ignore` says what work the repository
takes, which is a recorder's and a fixer's business (36), so it changes
only where a capture is offered.

Alternatives: leave an ignored dependency out of the report; not
taken, since the person who reads a scan still learns of a release and
of an advisory naming their pin. Ask no lookup about it; not taken,
for the same reason, and since a tier's scan would then hold no answer
for it.

### D3. The adapter's configuration names the drive's checkouts

`headwater capture` takes `--repo` many times. The checkouts read are
each `--repo`, else the configuration's `repositories`, else its
`repository`, else `.`. A new module, `crates/headwater/src/capture.rs`,
names each checkout's repository with `headwater_core::reading::repository`.
A checkout that names none, or a second checkout of a repository already
named, becomes a failure, `what` its path and `why` the reason, and is
not scanned. Each named checkout is scanned with `scan::scan` against
one `DriveStore` of the run's drive, in the order given, as a scan of it
alone would be. The schema admits `repository` or `repositories`, a list
of at least one string, not both.

The claim has the adapter read every repository of the drive in one
run. A host keeps each registered repository's names in `host.toml`'s
`registered_repositories`, but where its clone lies is the runner's own
configuration, which no claim gives to every tool, and weir's
attachment crate at headwater's pin refuses `repositories` in the
host's own drives. The inbox's settings already configure the adapter,
so its keeper names the checkouts there.

Alternatives: read `registered_repositories` and find each clone under
the runner's `repository_root`; not taken, since it reads another
tool's file for a path no contract fixes, and leaves the host's own
drives out. Scan each checkout the way it is given, a second of one
repository among them; not taken, since two reports of one repository
would offer one release to it twice and write its held state twice in
one run. Read a checkout with no name with no held state, as a scan
does; not taken, since `offered_to` names a repository, and a
checkout with no name has none to give.

### D4. A release several repositories use states the oldest pin's facts

A new module, `crates/headwater-core/src/drive.rs`, takes the reports
of the run's repositories, each with its name, in the order read, and
gives each release once, in the order of first appearance:

- **Who uses it.** Each repository whose report holds the release in a
  dependency's `newer`, with whether it is offered: its dependency is
  not `ignored`.
- **`offered_to`.** The names of those offered, each once, in order.
- **Stated for.** The repositories offered, else every one that uses
  it. Their oldest pin is found by the dependency's version rules,
  `Rules::of(identity, tag scheme)` as `Dependency::rules` gives them,
  the first read where two are alike or undecided. Its repository's
  `DependencyReport` and `ReleaseReport` give the capture's facts,
  move, steps by hand and `release.json`.
- **`advisories`.** The advisories any of the stated-for repositories'
  facts names, each once, sorted; else `unread` where any of theirs is
  `unread`; else the oldest pin's own word.
- **The key's label.** The first label a watch-list declaration of the
  identity gives in any report read, whether or not its repository
  uses an older version, so a release's key does not move as
  repositories fall behind.

`headwater_boomdrive::run` takes the run's repositories' reports and
builds one capture of each drive release, with `offered_to` among its
facts where any repository is offered.

The statement takes a dependency's pin as the oldest of its
declarations' pins, its level against that pin, and its advisories as
those naming any of its pins (4, 70, 71). The repositories a release is
offered to are, for the drive, that dependency's declarations. The
oldest pin gives the greatest level and every step by hand since any of
their pins, so no rule reads a smaller step than a repository would
take, and an advisory naming any of their pins reaches the rule that
matches advisories.

Alternatives: one capture for each repository; not taken, since the
inbox keeps one capture per key and the claim breaks with one capture
for each repository of a release. The newest pin's facts; not taken,
since a routine rule would bump a repository a major behind. Facts for
each repository inside `offered_to`, as objects; not taken, since weir
states a fact's values as text, numbers or truths, and the claim's
`offered_to` is a list of names. The advisories of the oldest pin
alone; not taken, since an advisory naming only a newer pin would
reach no rule.

### D5. A capture names each repository in its raw material, its excerpt and its failures

- `repositories.json`, at the key beside `release.json`: a JSON list of
  each repository that uses the release, in order, each with
  `repository`, `offered`, `pin`, `level`, `advisories` (the fact's
  value), `host_steps`, `moves` and `places`, its declarations'
  locations and claims.
- The excerpt's assertion: `<label> <version> is released; <repository>
  pins <pin>, <repository> pins <pin>.`, for each stated-for
  repository in order. Its `argues_with`: each place of their
  declarations, written `<repository>/<place>`, each once, in order.
- Each failure of a repository's report keeps its `what`, the location
  or the identity, and its `why` begins `<repository>: `.
- A release no repository takes carries no fact `offered_to`.

The claim keeps each repository's version in the raw material and the
brief, and millpond's brief is the item's excerpts (millpond 131). A
place is written under its repository, as a host's clones lie under
`<owner>/<name>/`, so `flake.nix:42` of two repositories never reads
as one.

Alternatives: `<repository>:<place>`; not taken, since `flake.nix:42`
would read `acme/web-app:flake.nix:42`, two colons of two meanings.
The repository in a failure's `what`; not taken, since the pack and a
reader take `what` as the declaration or the dependency, as now.
`offered_to = "none"`, as `advisories` says `none`; not taken, since a
reader of `offered_to` sends a place to each value, and `none` would
read as a repository's name.

## Risks / Trade-offs

- [A keeper leaves a repository of the drive out of the configuration]
  → its releases are offered to no repository from it. The site's
  how-it-fits page says the configuration names every checkout of the
  drive, and reading `host.toml` waits on a later change.
- [A run asks each repository's lookups apart] → a drive of many
  repositories asks one package's lookups once per repository whose
  tier is due. Each tier's cadence keeps the asks rare; sharing one
  answer waits on a later change.
- [The oldest pin's level holds back a repository a patch behind]
  → where another repository is a major behind, the routine rule does
  not match, and the release goes to a person for both. A person's
  `[updates] ignore` or a bump of the repository behind moves it.
- [The default rules still name `<repository>`] → until weir launches a
  kind with no repository, a drive's rule launches in the one
  repository it names, whatever `offered_to` says.
- [A reader of the excerpt's words] → its assertion and places change
  form. millpond keeps a key once, so a capture already kept keeps its
  words, and no rule reads an excerpt.

## Migration Plan

Nothing is migrated. A configuration naming `repository` reads as it
did. A report gains `ignored`. A drive's inbox settings that list
several checkouts under `repositories` get one capture per release
from the next run, and a release already captured under its key keeps
its capture.
