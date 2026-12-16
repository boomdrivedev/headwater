# Design

## Context

See proposal.md, Why. The rule is the accepted invariant
`a-gate-check-fails-what-it-cannot-read@8591711fbf84`. The scope is
boomdrive-design's ruling (batch 266), given in the brief:

- An input that `headwater check` cannot read fails only where its
  address names a repository that the binding names:
  `github:<owner>/<repo>`, or `<owner>/<repo>` as two segments of its
  address's path.
- Every other input that it cannot read is outside its scope. The
  report lists it with its address and its type as outside, and it
  passes.
- An input whose address the check cannot parse at all fails, naming
  it.

The decisions below are this change's own. They follow that ruling and
the written rules, and they are cheap to change.

What headwater does today:

- `Unread` holds a description, a location and a reason
  (`crates/headwater-core/src/declaration.rs`). It holds nothing of what
  the declaration fetches.
- `check::fails` scopes an unread declaration by `reading::types_of` of
  its description and `Config::names_dependency_of`.
- A flake input of any type other than `github` is unread, and its
  reason names its type (`flake.rs`, `NixLock::declaration`). devenv
  reads its lock through the same `NixLock`.

## Goals / Non-Goals

**Goals:** the check fails each unread declaration whose address names a
bound repository, and each one whose address it cannot parse. It passes
each other unread declaration, and lists it with its type and address.

**Non-Goals:** reading more of any input than a description reads now
(the archive reading is the bolt
`headwater-moves-a-tools-archives-with-its-source`); an address for a
declaration whose description reads no input.

## Decisions

### D1. A description gives the input of a declaration that it cannot read

`Unread` gains `input: Option<Input>`. `Input` holds `kind` (serialized
as `type`), `address`, and `locked`, which is the address that a lock
records it locked at, where that address is different. A description
gives an input only where it read one:

| profile | the unread declaration | type | address |
|---|---|---|---|
| `nix-flake`, `devenv` | a root input of any type, its original recorded | the original's `type` | the original as a flake reference; `locked` the locked one |
| `cargo` | a git dependency on another host | `git` | the `git` URL |
| `npm` | a dependency that names neither npm's registry nor GitHub | the scheme of what it names | what it names |
| `python` | a requirement whose URL is not on GitHub | the URL's scheme | the URL |
| `mise` | a tool on a backend that headwater does not read, a `cargo:` or `pipx:` tool from a repository, or a core tool that names no upstream | the backend, `core` for a core tool | the tool as written without its options (`[exe=…]`), `core:<tool>` for a core tool written bare |

A flake reference is `<type>:<owner>/<repo>[/<ref>]` for `github`,
`gitlab` and `sourcehut`; `flake:<id>[/<ref>]` for `indirect`;
`path:<path>` for `path`; and the recorded `url` for every other type.
A reference that lacks the fields its type needs gives no address.

A description builds the error of a declaration as `Unreadable`, a
reason and an optional input. `From<String>` gives an `Unreadable` with
no input, so each error that names no input stays as it is.

- Not taken: an address for every unread declaration, such as a crate's
  identity where `Cargo.lock` does not parse. That declaration names no
  repository and no address, so it fails as unparsed. A broken lock
  fails the check, as the invariant asks.
- Not taken: the input built in each description's caller from what the
  caller holds. Cargo's inherited workspace entries and Python's parsed
  requirement are known only inside `declaration`.

### D2. The repositories an address names

An address parses where it holds a `:` before its first `/`. Its path
is the text after that `:`. Where the path begins with `//`, the
authority up to the next `/` is cut. Its query and its fragment are cut
too. The path's segments are split by `/`, and each empty segment is
dropped. Each two segments that stand one after the other name the
repository `<owner>/<repo>`. A `.git` at the end of the second segment
is cut.

The rule reads each of these forms:

- `github:<owner>/<repo>/<ref>` gives the segments `owner`, `repo` and
  `ref`.
- `https://<host>/<owner>/<repo>/…` gives the path after the host.
- `git+ssh://git@github.com/<owner>/<repo>.git` gives the path after
  the authority.
- An scp-like `git@<host>:<owner>/<repo>.git` gives the path after the
  `:`.
- mise's `ubi:<owner>/<repo>` gives the path after the backend.

An address with no `:`, or with a `/` before its first `:`, does not
parse. A declaration that gives no address, or gives an address that
does not parse, is unparsed. Where a declaration gives both an address
and a `locked` address, it is unparsed if either of them does not
parse.

- Not taken: only the first two segments of the path. A release asset's
  URL on a registry has its owner and repository deeper in its path, as
  `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/…`
  does.
- Not taken: any two segments, not only two that stand together. That
  makes a match from words that the address does not join.

### D3. The binding names a repository by its dependency channel

The binding names `<owner>/<repo>` where `Config::dependency_channel`
gives a channel for `pkg:github/<owner>/<repo>`. That happens where a
`[[timber]]` or `[[git]]` entry names the repository outright or by a
prefix, with the same closeness that holds its pins. So
`pkg:github/boomdrivedev/` names `boomdrivedev/boomdrive-cloud`. A
`[[timber]]` entry `pkg:cargo/weir` names no repository.

- Not taken: a test of its own over the entries' spellings. A second
  test could drift from the test that chooses a pin's channel.

### D4. The check judges each address of a flake input

A flake input is in the check's scope where its original's address or
its locked address names a bound repository. An `indirect` input's
original is `flake:<id>`, which names no repository, and its lock
records the repository that the registry resolved. The report gives
the original's address, which `flake.nix` writes, and gives `locked`
only where that address is different.

### D5. The scope of each unread declaration

`check.rs` gives each unread declaration a `Scope`:

- `Bound(repository)`: an address names a bound repository. It fails.
- `Unparsed`: it gives no address, or an address that does not parse.
  It fails.
- `Outside`: every address it gives parses, and none names a bound
  repository. It passes.

`UnreadCheck` holds the description, the location, the reason, the
input, the scope, and `fails`, which is true for `Bound` and for
`Unparsed`. `Counts.unread` counts the declarations that fail.
`Check::passed` requires that number to be none. A declaration of no
description, such as the tiers declaration's, gives no address, so it
is unparsed and fails.

```json
"unread": [
  {"description": "nix-flake", "location": "flake.lock#/nodes/rex",
   "reason": "the input rex is of type tarball, …", "type": "tarball",
   "address": "https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz",
   "scope": "outside", "fails": false},
  {"description": "nix-flake", "location": "flake.lock#/nodes/boomdrive-aarch64-darwin",
   "reason": "…", "type": "tarball", "address": "https://registry.timber.dev/…/boomdrivedev/boomdrive-cloud/v1.4.0/boomdrive-aarch64-darwin.tar.gz",
   "scope": "bound", "repository": "boomdrivedev/boomdrive-cloud", "fails": true},
  {"description": "cargo", "location": "Cargo.toml#/dependencies/serde",
   "reason": "the lock Cargo.lock does not parse: …", "scope": "unparsed", "fails": true}
]
```

- Not taken: `fails` alone. It does not say why a declaration fails, or
  which repository puts it in the scope.

### D6. The text gives the scope before the reason

```text
flake.lock#/nodes/rex (nix-flake): outside the check's scope: tarball https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz names no repository the binding names: the input rex is of type tarball, …
flake.lock#/nodes/boomdrive-aarch64-darwin (nix-flake): unread: tarball https://registry.timber.dev/…/boomdrive-aarch64-darwin.tar.gz names boomdrivedev/boomdrive-cloud: …
flake.lock#/nodes/odd (nix-flake): unread: tarball odd-archive cannot be parsed: …
Cargo.toml#/dependencies/serde (cargo): unread: the lock Cargo.lock does not parse: …
```

### D7. The types of each description are removed

`reading::Types`, each module's `TYPES`, the third column of
`reading::DESCRIPTIONS`, `reading::types_of` and
`Config::names_dependency_of` decide nothing now, so they are removed
with their tests.

### D8. Record 0012 is amended

Record 0012's D2 has the scope by the types of each description. This
change amends it to the scope of D2, D3 and D5 here. The scope by types
becomes an option not taken, with the ruling's reason. Boom takes no
new claim. The invariant is the rule, and the scope is headwater's own.

## Risks / Trade-offs

- [An unread declaration that names no input fails, where before the
  check passed it by its description's types, such as a `go.mod` that
  does not parse or a `Dockerfile`'s build argument] → the invariant
  asks for this, since the check cannot show that such a declaration
  holds nothing in its scope. The line gives the location and why.
- [An address names a bound repository by chance, as two path segments
  spelt `<owner>/<repo>` that mean something else] → the check fails
  and names the repository. A false failure is the safe side of a gate.
- [A description stops giving an input, and its unread declarations
  fail] → each description's unit tests hold the input it gives.

## Migration Plan

None in headwater. A consumer's gate that failed on a tarball input of
a third party passes once it takes this version. A consumer's gate that
passed on a `go.mod` or a `Dockerfile` that headwater cannot read now
fails, and the line names that file.
