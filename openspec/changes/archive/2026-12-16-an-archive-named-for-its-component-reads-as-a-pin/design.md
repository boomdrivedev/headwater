## Context

See proposal.md for why. What the design rests on:

- **The archive's form.** `Archive::of` in
  `crates/headwater-core/src/flake.rs` reads an `https` address with no
  query or fragment whose path ends `/<owner>/<repo>/<tag>/<file>`,
  `<tag>` read by `TagScheme::of_ref`, and `<file>` beginning with
  `<repo>-` (record 0022, D1).
- **The component in the binding.** A `[[timber]]` entry's optional
  `component` names the component of the publishing repository where it
  publishes more than one. The timber lookup finds the channel of that
  component; with none named, it finds a channel of no component or of
  the component named for the repository (`timber.rs`, `channel_at`).
  `Config::timber_for` gives the `[[timber]]` entry that names an
  identity closest (record 0009).
- **The reading.** `read_repository` reads `.config/headwater.toml`
  before any description, then calls each bound description as
  `reading::Description`, `fn(&Files) -> Option<Deps>`.
- **The bump.** `bump::verdict` attests the tag
  `dependency.tag_scheme().tag_of(version)` only where the dependency's
  channel is a `[[timber]]` entry's (record 0023).

## Goals / Non-Goals

**Goals:**

- The closed binary reads as a declaration of
  `pkg:github/boomdrivedev/boomdrive-cloud`, pinned at the version that
  its tag spells, under the tag's scheme, so the check holds it and the
  bump moves it as any archive input.
- A GitHub release's file stays unread under every binding.
- The reading is tested as units against lock and `flake.nix` texts
  written in the tests, and the bump's plan with no process
  (`logic-is-tested-as-units-and-few-tests-run-the-binary`).

**Non-Goals:**

- No change to the archive input's declaration, claims or move.
- No change to the check or the bump's code.

## Decisions

### D1. A file named for the component that the binding names

`Archive::of` reads the address's last four parts and its tag, and no
longer judges the file. The flake description takes an archive input
whose file begins with `<repo>-`, or with `<component>-` where
`Config::timber_for(pkg:github/<owner>/<repo>)` names `<component>`.
The component comes from the entry that the timber lookup reads, so the
reading takes a file of a component exactly where the lookup can find
that component's channel.

Alternatives:

- The component that the tag's prefix names, as `boomdrive` of the tag
  `boomdrive-v1.4.0`. Not taken: a GitHub release of a repository that
  tags each component, as
  `https://github.com/acme/tools/releases/download/cli-v1.2.3/cli-x86_64-linux.tar.gz`,
  would read as `pkg:github/releases/download`.
- Any file, where an entry names `pkg:github/<owner>/<repo>`. Not
  taken: the file would name no component, and a file of another
  component of the repository would read as the binding's component.

### D2. A dependency description reads under the binding

`reading::Description` becomes `fn(&Files, &Config) -> Option<Deps>`,
and `read_repository` passes the configuration that it read. `NixLock::read`
takes the binding; `flake::read` and `devenv::read` stay the readings
under no binding, and each other description ignores the binding. So
the flake description's module and its tests keep their readings, and
`DESCRIPTIONS` names the binding's reading of the two Nix locks.

Alternatives:

- The flake description parses `.config/headwater.toml` from the files
  itself. Not taken: the binding would be read twice, and a file that
  does not parse would be refused in one reading and not the other.
- The reading takes every file as an archive and a later step drops
  those named for no component. Not taken: the reading would hold
  declarations that no description stands by, between two steps.

### D3. The record and the claim

Record 0022's D1 takes the component's form, and its "Bad" consequence
that the closed binary stays unread goes. The decision
`a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names`
takes a new version on `@2d9158301610` through `boom propose --amends`,
which the person has not accepted, so record 0022 stays proposed.

## Risks / Trade-offs

- [A binding that names boomdrive-cloud with no `component`] → the
  closed binary stays unread, naming its type; the timber lookup could
  not find the component's channel either, so the binding names the
  component to take it.
- [A `[[timber]]` prefix entry with a `component`] → each repository it
  names takes files of that component. The entry names the component
  for each of them already, for the timber lookup.
