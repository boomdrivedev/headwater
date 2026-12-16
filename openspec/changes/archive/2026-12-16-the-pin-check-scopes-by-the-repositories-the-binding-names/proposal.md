# Proposal

## Why

`headwater check` scopes an unread declaration by the kinds of package
its dependency description can declare. Its scope must be by identity.
The accepted invariant `a-gate-check-fails-what-it-cannot-read@8591711fbf84`
says "A thing is in its scope where it may hold what the check judges",
and its "does not break it" list names "a third party's package that no
binding names" and an input shown to hold nothing in its scope. Under
the scope by kind, a family consumer's check fails each flake input of
type `tarball`, because a flake input can be a GitHub repository. So
crew's `pendingyou` tarball on npm's registry, the `rex` tarball on
`pkgs.superlogical.com`, and devenv's archive inputs fail the check,
although none of them can hold a pin of a producer that the binding
names. boomdrive-design ruled this scope wrong as built (batch 266).

## What Changes

- Each dependency description gives the input of a declaration that it
  cannot read, where it read one: the input's type and its address. A
  flake or devenv input gives the type that its lock records, and the
  address of its original reference and of its locked reference. A
  Cargo git dependency on another host gives `git` and its URL. An npm
  dependency or a Python requirement that names neither its registry
  nor GitHub gives what it names. A mise tool on a backend that
  headwater does not read, or a core tool that names no upstream, gives
  its backend and the tool as written.
- The check judges each unread declaration by its address:
  - Where the address names a repository that the binding names, the
    declaration is in the check's scope and fails it. An address names
    the repository `<owner>/<repo>` as `github:<owner>/<repo>`, or as
    two segments of its address's path, one after the other.
  - Where the address names no such repository, the declaration is
    outside the check's scope. The check lists it with its address and
    its type, and it passes.
  - Where the declaration gives no address, or the check cannot parse
    its address, the declaration fails the check. The check names it.
- The text gives each unread declaration one line, with the verdict
  first: `unread` with the repository its address names, `unread` with
  no address, or `outside the check's scope` with its type and address.
  The JSON's `unread` list gives each declaration's `type`, `address`
  and `locked`, its `scope` (`bound`, `outside` or `unparsed`), the
  bound `repository`, and `fails`.
- The Package URL types of each description (`Types`, each module's
  `TYPES`, the third column of `reading::DESCRIPTIONS`,
  `reading::types_of`, `Config::names_dependency_of`) are removed. They
  decide nothing now.
- **BREAKING** for a consumer's gate: an unread declaration that gives
  no address now fails the check, whatever kind of package its
  description can declare, as a `go.mod` that does not parse does. An
  unread input whose address names no bound repository now passes.
- Record 0012 and the site's account of the check say how the scope is
  set by the address.

Out of scope:

- How headwater reads an archive input. Reading a tool's archive named
  for its component as a pin is a separate fix, on the bolt
  `headwater-moves-a-tools-archives-with-its-source`. Until that fix
  lands, boomdrive-cloud's closed binary is an unread tarball input. It
  is in the check's scope where the binding names
  `boomdrivedev/boomdrive-cloud`, and outside it otherwise.
- The address of an unread declaration whose description reads no
  input: a file that does not parse, a GitHub Actions step with no ref,
  a `Dockerfile` image with a build argument, a watch-list entry, and a
  mise tool written by its registry's short name. Each of these fails
  the check as it does now. No later change is planned for them.
- `headwater scan` reports an unread declaration as it does now (1). Its
  JSON gains the declaration's input, where one is given.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pin-check`: an unread declaration is in the check's scope where its
  address names a repository that the binding names, or where it gives
  no address that the check can parse. Every other unread declaration
  is outside the scope, listed and passed. The requirement that scoped
  by the types of each description is removed. The text and the JSON
  give each unread declaration's input and scope.

## Impact

- `crates/headwater-core`: `declaration.rs` (`Input`, `Unreadable`,
  `Unread.input`), the descriptions that give an input (`flake.rs`, which
  `devenv.rs` reads through, `cargo.rs`, `npm.rs`, `python.rs` and
  `mise.rs`), `check.rs` (`Scope`, `UnreadCheck`), `config.rs`
  (`names_dependency_of` removed), and `reading.rs` (`Types` removed).
  Every other description builds its `Unread` with no input.
- `crates/headwater`: the text of `check.rs`.
- Tests: `crates/headwater-core/tests/check.rs`,
  `crates/headwater-core/tests/reading.rs`, the descriptions' unit tests,
  `crates/headwater/tests/check.rs`.
- `docs/adr/0012-the-check-fails-a-pin-it-cannot-show-held-and-asks-nothing-of-an-unbound-one.md`,
  `site/src/content/docs/how-it-works.mdx`, `README.md`.
