# pin-check Specification

## Purpose
`headwater check`, the required check of a consumer's main gate: it
holds each pin of each dependency that has a dependency channel to that
channel, and refuses a pin the channel never held
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
`each-pin-on-main-is-on-its-dependency-channel`).

## Requirements

### Requirement: The check reads a checkout and its binding

`headwater check` SHALL read the checkout that `--repo` names, else the
current directory, with its `.config/headwater.toml`, and SHALL hold
each pin of each declaration of every dependency that has a dependency
channel to that channel
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: Two declarations of one producer

- **WHEN** the binding names `pkg:github/boomdrivedev/flume` for timber's `stable` channel, and the checkout declares flume at `0.31.2` in `flake.lock` and at `0.31.0` in `mise.toml`
- **THEN** the check asks whether `stable` held `0.31.2` and whether it held `0.31.0`, and gives each pin with its location

### Requirement: The check writes nothing

The check SHALL write nothing: it SHALL open no store, keep no notes,
and change no file of the checkout or of headwater's folders, and SHALL
ask every pin's channel on every run, whatever a scan holds
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A check after a scan

- **WHEN** `headwater check` runs in a checkout an hour after a scan that answered for every tier
- **THEN** it asks each pin's dependency channel, opens no store, and leaves the checkout's tracked and untracked files as they were

### Requirement: A timber channel held a version its chain moved it to

A pin of a dependency whose dependency channel is a `[[timber]]` entry
SHALL be held where the channel's head, or a promotion of its chain,
moved the channel to the pin's version, by the dependency's version
rules; and otherwise SHALL be refused, saying the channel never held it
and naming the channel's head (`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A version only beta held

- **WHEN** flume is pinned at `0.32.0`, the binding names flume for `stable`, and `stable` was promoted to `0.31.0` and then `0.31.2`, while `beta` holds `0.32.0`
- **THEN** the pin is refused, saying flume's `stable` never held `0.32.0` and that its head is `0.31.2`

#### Scenario: A version the channel held and has left

- **WHEN** flume is pinned at `0.31.0`, and `stable` was promoted to `0.31.0` and then `0.31.2`
- **THEN** the pin is held by `stable`

### Requirement: A branch held a commit on its line

A pin of a dependency whose dependency channel is a `[[git]]` entry
SHALL be held where the commit its declaration's lock records is the
branch's head or a commit the head descends from; and otherwise SHALL be
refused, saying the commit is not on the branch
(`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A commit only another branch holds

- **WHEN** the binding names `pkg:github/boomdrivedev/schemas` for the branch `stable`, and `flake.lock` locks the input `schemas` at `9f2c1a07`, which `stable` does not descend from
- **THEN** the pin is refused, saying `9f2c1a07` is not on boomdrivedev/schemas `stable`

#### Scenario: A commit behind the head

- **WHEN** `flake.lock` locks `schemas` at `3713d313`, and `stable`'s head `1a77e0c4` descends from it
- **THEN** the pin is held by `stable`

#### Scenario: A revision in devenv.lock only beta held

- **WHEN** the binding names schemas for the branch `stable`, and `devenv.lock` locks the input `schemas` at `9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5`, which `stable` does not descend from
- **THEN** the pin at `devenv.lock#/nodes/schemas` is refused, saying `9f2c1a07e0b1c2d3e4f5a6b7c8d9e0f1a2b3c4d5` is not on boomdrivedev/schemas `stable`, and the check exits 1

### Requirement: A pin the check cannot show held fails it

A pin SHALL be refused where it gives nothing its channel can be asked
about, a timber channel's pin unknown or a branch's commit not recorded,
naming why; and SHALL be unreached, naming the lookup's words, where its
channel cannot be asked. Either SHALL fail the check
(`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A pin at a branch for a timber channel

- **WHEN** the binding names sluice for timber's `stable`, and `flake.lock` records sluice at the ref `main`, so its pin is unknown
- **THEN** the pin is refused, naming that its pin is unknown and `main`

#### Scenario: No timber serving process

- **WHEN** the binding names flume for timber's `stable`, and nothing answers at timber's address
- **THEN** flume's pin is unreached, naming the address and that `timber status --page` in a checkout of boomdrivedev/flume starts it, and the check fails

### Requirement: A dependency that has no dependency channel is not asked about

The check SHALL ask about no dependency whose identity no `[[timber]]`
or `[[git]]` entry names, and SHALL count those dependencies as having
no dependency channel.

#### Scenario: A third party's package

- **WHEN** the checkout declares `pkg:npm/lodash` at `4.17.21`, and no entry names it
- **THEN** no channel is asked about lodash, and the check counts one dependency with no dependency channel

### Requirement: A binding the check cannot read refuses it

Where `.config/headwater.toml` is refused, the check SHALL ask nothing,
name the refusal, and exit 2, since it cannot know any pin's channel.

#### Scenario: A misspelt release lookup

- **WHEN** `[binding] release_lookups` names `timbr`
- **THEN** the check asks no channel, names `timbr` in its refusal, and exits 2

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

### Requirement: The exit says whether every pin is held

The check SHALL exit 0 where every pin it holds to a channel is held,
none among them included, and no declaration in its scope is unread; 1
where any pin is refused or unreached, or any declaration in its scope
is unread; and 2 where it refused its input.

#### Scenario: Every pin held

- **WHEN** every pin of every dependency that has a dependency channel is held, and every declaration in the check's scope was read
- **THEN** the check exits 0

#### Scenario: One pin refused

- **WHEN** one pin is refused and every other is held
- **THEN** the check exits 1

#### Scenario: One declaration in the check's scope unread

- **WHEN** every pin is held, and one declaration in the check's scope is unread
- **THEN** the check exits 1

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

### Requirement: An archive input is a pin held to its tool's channel

Each archive input of a flake SHALL be a pin of its tool, held to the
tool's dependency channel by its version as an input at a tag is, and
given with its own location
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: flume's source and its archives on stable

- **WHEN** the binding names flume for timber's `stable`, which was promoted to `0.56.0`, and `flake.lock` pins flume at `v0.56.0` by the input `flume` and by its archive inputs `flume-aarch64-darwin`, `flume-aarch64-linux` and `flume-x86_64-linux`
- **THEN** the check holds four pins of flume by `stable`, one at each input's location, `flake.lock#/nodes/flume-aarch64-darwin` among them

#### Scenario: An archive only beta held

- **WHEN** the address of `flume-aarch64-linux` names the tag `v0.57.0`, which only `beta` held, and `stable`'s head is `0.56.0`
- **THEN** the pin at `flake.lock#/nodes/flume-aarch64-linux` is refused, naming it by its label: `flume-aarch64-linux's stable never held 0.57.0; its head is 0.56.0`, and the check fails

#### Scenario: A file of a GitHub release

- **WHEN** the binding names `pkg:github/acme/cli` for timber's `stable`, which held 1.2.3 and never 1.3.0, and `flake.lock` takes cli's file for `x86_64-linux` at `https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz`
- **THEN** the pin at `flake.lock#/nodes/cli-x86_64-linux` is refused, since `stable` never held 1.3.0, and the check fails

#### Scenario: A file of a tool with no channel

- **WHEN** no entry of the binding names `pkg:github/acme/cli`
- **THEN** the check asks nothing about cli, counts it among the dependencies with no dependency channel, and fails nothing for it

### Requirement: The check says why a newer version is not offered

Where a pin's timber channel is at a newer version, and timber could not
read whether a version since the pin, up to that one, holds a breaking
change, the check SHALL give, beside the pin's verdict, the reason that a
scan gives, in its text and as `not_offered` in its JSON. It SHALL change
no verdict and no exit.

#### Scenario: A version that timber cannot read

- **WHEN** sluice is pinned at 0.97.2, which `stable` held, `stable`'s head is 0.98.0, and timber could not read of 0.98.0, with `the store did not answer`
- **THEN** the pin is held, the text gives under its line that 0.98.0 is not offered and `the store did not answer`, and the check exits 0

#### Scenario: A pin at the head

- **WHEN** sluice is pinned at 0.98.0, `stable`'s head, in the same case
- **THEN** the check gives the pin's line alone
