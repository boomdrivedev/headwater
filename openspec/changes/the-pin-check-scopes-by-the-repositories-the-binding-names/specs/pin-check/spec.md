## ADDED Requirements

### Requirement: An unread input of a Nix lock gives its type and its addresses

A root input of `flake.lock` or `devenv.lock` that its description
could not read SHALL give the type that its original records, the
address of its original as a flake reference, and the address of its
locked reference where that address is different
(`a-gate-check-fails-what-it-cannot-read`).

#### Scenario: A tarball input

- **WHEN** the root input `rex` of `flake.lock` is of type `tarball` at `https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz`, and its locked reference has the same address
- **THEN** `flake.lock#/nodes/rex` is unread with the type `tarball`, that address, and no locked address

#### Scenario: An indirect input

- **WHEN** the root input `nixpkgs` of `flake.lock` is of type `indirect` with the id `nixpkgs`, and its lock records it on GitHub at `NixOS/nixpkgs`
- **THEN** it is unread with the type `indirect`, the address `flake:nixpkgs`, and a locked address that begins with `github:NixOS/nixpkgs/`

### Requirement: Another unread declaration gives the input it names

A declaration that its description could not read SHALL give what it
names, and its type, where it names more than a version: a Cargo git
dependency on another host, `git` and its URL; an npm dependency or a
Python requirement that names neither its registry nor GitHub, the
address and its scheme; a mise tool that headwater does not read, the
tool as written without its options, and its backend. Every other SHALL give no input.

#### Scenario: A git dependency on another host

- **WHEN** `Cargo.toml` declares `a` from the git repository `https://gitlab.com/acme/a.git`
- **THEN** `Cargo.toml#/dependencies/a` is unread with the type `git` and that address

#### Scenario: A mise tool on a backend headwater does not read

- **WHEN** `mise.toml` names the tool `aqua:BurntSushi/ripgrep`
- **THEN** it is unread with the type `aqua` and the address `aqua:BurntSushi/ripgrep`

#### Scenario: A file that does not parse

- **WHEN** `Cargo.lock` does not parse, and `Cargo.toml` declares `serde`
- **THEN** `Cargo.toml#/dependencies/serde` is unread and gives no input

### Requirement: An address names the repositories of its path

An address SHALL be parsed where it holds a `:` before its first `/`.
Its path SHALL be the text after that `:`, with any authority that
follows `//` cut, and with its query and its fragment cut. Each two
segments of the path that stand one after the other SHALL name the
repository `<owner>/<repo>`, with a `.git` at the end of `<repo>` cut.
So `github:<owner>/<repo>` names `<owner>/<repo>`. An address with no
`:`, or with a `/` before its first `:`, SHALL not be parsed.

#### Scenario: A release asset on a registry

- **WHEN** an input's address is `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/v1.4.0/boomdrive-aarch64-darwin.tar.gz`
- **THEN** it names `boomdrivedev/boomdrive-cloud`, among the other pairs of its path

#### Scenario: A git URL with a user and a suffix

- **WHEN** an address is `git+ssh://git@gitlab.com/acme/tools.git?ref=main`
- **THEN** it names `acme/tools`, and does not name the host

#### Scenario: Text that is no address

- **WHEN** a tarball input records the URL `odd-archive`
- **THEN** its address is not parsed

### Requirement: An unread declaration whose address names a bound repository fails the check

An unread declaration SHALL be in the check's scope where an address it
gives names a repository whose `pkg:github/<owner>/<repo>` a
`[[timber]]` or `[[git]]` entry names, outright or by a prefix; or where
it gives no address, or one that cannot be parsed. The check SHALL name
each with its location, description, why, address and repository where
it has them, count it as unread, and fail
(`a-gate-check-fails-what-it-cannot-read`;
`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A Cargo.lock that does not parse

- **WHEN** the binding names the prefix `pkg:github/boomdrivedev/` for timber's `stable`, `Cargo.toml` declares `serde`, and `Cargo.lock` does not parse
- **THEN** `Cargo.toml#/dependencies/serde` is unread, naming that the lock `Cargo.lock` does not parse with the parser's words, the check counts one unread declaration, and it exits 1

#### Scenario: A tool's archive whose address names a bound repository

- **WHEN** the binding names the prefix `pkg:github/boomdrivedev/` for timber's `stable`, and the root input `boomdrive-aarch64-darwin` of `flake.lock` is of type `tarball` at `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/v1.4.0/boomdrive-aarch64-darwin.tar.gz`
- **THEN** `flake.lock#/nodes/boomdrive-aarch64-darwin` is unread, naming `boomdrivedev/boomdrive-cloud`, and the check exits 1

#### Scenario: An address that cannot be parsed

- **WHEN** the binding names the prefix `pkg:github/boomdrivedev/`, and the root input `odd` of `flake.lock` is of type `tarball` at the URL `odd-archive`
- **THEN** `flake.lock#/nodes/odd` is unread, naming that its address `odd-archive` cannot be parsed, and the check exits 1

#### Scenario: An indirect input that its lock resolves to a bound repository

- **WHEN** the binding names `pkg:github/boomdrivedev/schemas` for the branch `stable`, and the root input `schemas` of `flake.lock` is of type `indirect`, which its lock records on GitHub at `boomdrivedev/schemas`
- **THEN** `flake.lock#/nodes/schemas` is unread, naming `boomdrivedev/schemas`, and the check exits 1

#### Scenario: Every pin held and one declaration unread

- **WHEN** every pin of every dependency that has a dependency channel is held, and `package.json` does not parse while the binding names the prefix `pkg:github/boomdrivedev/`
- **THEN** `package.json` is unread, since it gives no address, and the check exits 1

### Requirement: An unread declaration whose addresses name no bound repository fails nothing

A declaration that the check could not read SHALL be outside the
check's scope where each address it gives can be parsed, and none of
them names a repository that the binding names. The check SHALL list it
with its location, its description, its type, its address, why it could
not be read, and that it is outside the scope. It SHALL not count it as
unread, and SHALL fail nothing.

#### Scenario: Third parties' tarballs

- **WHEN** the binding names the prefix `pkg:github/boomdrivedev/` for timber's `stable`; the root input `pendingyou` of `flake.lock` is a tarball at `https://registry.npmjs.org/pendingyou/-/pendingyou-0.41.0.tgz`; its root input `rex` is a tarball at `https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz`; the root input `rex` of `devenv.lock` is a tarball at `https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz`; and every pin of every dependency that has a dependency channel is held
- **THEN** each of the three is listed outside the check's scope with the type `tarball` and its address, no declaration is counted unread, and the check exits 0

#### Scenario: A tool's archive where the binding does not name its repository

- **WHEN** the binding names `pkg:github/boomdrivedev/flume` alone, and the root input `boomdrive-aarch64-darwin` of `flake.lock` is a tarball at `https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/v1.4.0/boomdrive-aarch64-darwin.tar.gz`
- **THEN** `flake.lock#/nodes/boomdrive-aarch64-darwin` is outside the check's scope and fails nothing

#### Scenario: A git dependency on another host

- **WHEN** the binding names the prefix `pkg:github/boomdrivedev/`, and `Cargo.toml` declares `a` from the git repository `https://gitlab.com/acme/a.git`
- **THEN** `Cargo.toml#/dependencies/a` is outside the check's scope with the type `git` and that address, and fails nothing

## MODIFIED Requirements

### Requirement: The text gives each pin and the counts

Without `--json`, the check SHALL print a line for each pin it holds to
a channel: its label or identity, pin, location, channel, and `held`,
`refused` or `unreached` with why; a line for each declaration it could
not read: its location, description, `unread` or `outside the check's
scope`, its type, address and what the address names where it gives
one, and why; and a last line counting pins held, refused and
unreached, declarations unread, and dependencies with no dependency
channel.

#### Scenario: One pin refused

- **WHEN** flume's pin `0.32.0` is refused and schemas' pin is held, and `headwater check` runs with no flags
- **THEN** the text gives flume's line with `refused` and why, schemas' line with `held`, and a last line counting one held, one refused, none unreached and none unread

#### Scenario: One declaration unread

- **WHEN** schemas' pin is held, and `Cargo.toml#/dependencies/serde` is unread since `Cargo.lock` does not parse, while the binding names the prefix `pkg:github/boomdrivedev/`
- **THEN** the text gives schemas' line with `held`, a line for `Cargo.toml#/dependencies/serde` with `cargo` and `unread` with why, and a last line counting one held and one unread

#### Scenario: A tool's archive in the scope

- **WHEN** the root input `boomdrive-aarch64-darwin` of `flake.lock` is a tarball whose address names `boomdrivedev/boomdrive-cloud`, and the binding names the prefix `pkg:github/boomdrivedev/`
- **THEN** the text gives `flake.lock#/nodes/boomdrive-aarch64-darwin (nix-flake): unread: tarball <address> names boomdrivedev/boomdrive-cloud: <why>`

#### Scenario: An address that cannot be parsed in the text

- **WHEN** the root input `odd` of `flake.lock` is a tarball at the URL `odd-archive`
- **THEN** the text gives `flake.lock#/nodes/odd (nix-flake): unread: tarball odd-archive cannot be parsed: <why>`

#### Scenario: A tarball outside the scope

- **WHEN** the root input `rex` of `flake.lock` is of type `tarball` on `pkgs.superlogical.com`, and the binding names the prefix `pkg:github/boomdrivedev/`
- **THEN** the text gives `flake.lock#/nodes/rex (nix-flake): outside the check's scope: tarball <address> names no repository the binding names: <why>`, and a last line counting none unread

### Requirement: One JSON document for a program

`headwater check --json` SHALL print one JSON document holding all the
text gives: each pin with its identity, label, location, pin, channel
and verdict with why; each declaration it could not read with its
location, description, why, its input's `type`, `address` and `locked`
address where it gives them, its `scope` (`bound`, `outside` or
`unparsed`), the `repository` its address names where it is `bound`,
and whether it fails the check; and the counts, declarations unread
among them.

#### Scenario: JSON for the gate's record

- **WHEN** `headwater check --json` runs and flume's pin is refused
- **THEN** it prints one JSON document whose entry for flume names its pin, `stable` and `refused` with why

#### Scenario: JSON of an unread declaration

- **WHEN** `headwater check --json` runs, `Cargo.toml#/dependencies/serde` is unread since `Cargo.lock` does not parse, and the root input `rex` of `flake.lock` is a tarball on `pkgs.superlogical.com`
- **THEN** the document's entry for `Cargo.toml#/dependencies/serde` has the scope `unparsed` and fails the check, its entry for `flake.lock#/nodes/rex` has the type `tarball`, its address and the scope `outside` and does not fail it, and its counts hold one unread

## REMOVED Requirements

### Requirement: A description's scope is the types of identity it can declare

**Reason**: The check's scope is set by identity, not by the kind of
package that a description can declare. An unread declaration is in the
scope where an address it gives names a repository that the binding
names, or where it gives no address that the check can parse
(boomdrive-design, batch 266;
`a-gate-check-fails-what-it-cannot-read`). The types decide nothing
now.

**Migration**: A program reads each unread declaration's `scope`,
`repository` and `fails` in the check's JSON. A `go.mod` or a
`Dockerfile` that headwater cannot read now fails the check, since it
gives no address. A third party's tarball input now passes it, listed
as outside the scope.

### Requirement: An unread declaration in the check's scope fails it

**Reason**: The check's scope is set by the repositories that an unread
declaration's address names, not by its description (boomdrive-design,
batch 266; `a-gate-check-fails-what-it-cannot-read`). The requirement
"An unread declaration whose address names a bound repository fails the
check" states it.

**Migration**: A flake input of a type other than `github` fails only
where an address it gives names a bound repository, or cannot be
parsed. A file that does not parse, such as `go.mod`, fails whatever
its description, since it gives no address.

### Requirement: An unread declaration outside the check's scope fails nothing

**Reason**: An unread declaration is outside the check's scope where
each address it gives parses and names no bound repository, not where
its description can declare no type that the binding names. The
requirement "An unread declaration whose addresses name no bound
repository fails nothing" states it.

**Migration**: A `go.mod` that does not parse now fails the check. A
flake input whose address names no bound repository passes, listed with
its type and its address.
