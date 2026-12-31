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

### Requirement: A producer that has released nothing on its channel is red

Where nothing has moved a timber channel that the producer's policy
declares, each known pin held to it SHALL be refused, saying `not yet:
<repository> has released nothing on <channel>; the pin <version> cannot
have come from it`. A channel that the policy does not declare, or whose
policy cannot be read, SHALL be unreached, saying which.

#### Scenario: A declared channel with no release

- **WHEN** the binding names flume for `nightly`, flume's policy declares `nightly`, nothing has moved it, and flume is pinned at `0.32.0`
- **THEN** the pin is refused with `not yet: boomdrivedev/flume has released nothing on nightly; the pin 0.32.0 cannot have come from it`, and the check exits 1

#### Scenario: A misspelt channel

- **WHEN** the binding names flume for `stabel`, which flume's policy does not declare
- **THEN** the pin is unreached, saying that the policy declares no channel `stabel` and naming the channels that have moved, and the check exits 1

### Requirement: The default branch takes no bolt's channel

With `--onto <branch>`, each `[[timber]]` entry of the checkout's settings
that names a bolt's channel, `alpha/<name>`, SHALL fail the check where
the branch is the repository's default one, saying what to do, and SHALL be
named and fail nothing on another. Without the flag the check SHALL say of
each such entry that it was not judged, and fail nothing for it.

#### Scenario: Onto the default branch

- **WHEN** the clone's HEAD names `trunk`, the settings name flume for `alpha/x`, and the check runs with `--onto trunk`
- **THEN** the text names `alpha/x`, flume and `trunk`, says to name a channel that `trunk` may follow and to move each pin, and the check exits 1

#### Scenario: Onto a bolt

- **WHEN** the same check runs with `--onto bolt/x`, and every pin is held
- **THEN** the text names `alpha/x` as one that `bolt/x` may take and `trunk` may not, and the check exits 0

#### Scenario: No branch given

- **WHEN** the same check runs without `--onto`, and every pin is held
- **THEN** one line says that `alpha/x` was not judged and to give the branch by `--onto`, and the check exits 0

#### Scenario: No bolt's channel

- **WHEN** the settings name no channel that begins with `alpha/`
- **THEN** the text says nothing of one, with or without `--onto`, and the JSON has no `bolt_channels`

### Requirement: The default branch is the one that the clone's HEAD names

With `--onto`, the check SHALL take as the default branch the one that the
HEAD of the clone names, a bare repository's or the main checkout's,
fetching nothing. Where that HEAD names no branch, or the clone holds no
branch of the name given, the check SHALL ask nothing, say so on standard
error, and exit 2.

#### Scenario: A HEAD that names no branch

- **WHEN** the clone's HEAD is detached, and the check runs with `--onto trunk`
- **THEN** it says that the default branch cannot be read, since the clone's HEAD names no branch, and exits 2

#### Scenario: A branch that the clone does not hold

- **WHEN** the check runs with `--onto origin/trunk`, and the clone holds no branch of that name
- **THEN** it says that the clone holds no branch `origin/trunk`, and exits 2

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
channel cannot be asked. Either SHALL fail the check, save for a pin that
the base of `--base` holds
(`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A pin at a branch for a timber channel

- **WHEN** the binding names sluice for timber's `stable`, and `flake.lock` records sluice at the ref `main`, so its pin is unknown
- **THEN** the pin is refused, naming that its pin is unknown and `main`

#### Scenario: No timber serving process

- **WHEN** the binding names flume for timber's `stable`, and nothing answers at timber's address
- **THEN** flume's pin is unreached, naming the address and that `timber status --page` in a checkout of boomdrivedev/flume starts it, and the check fails

### Requirement: A dependency that has no dependency channel is not asked about

The check SHALL ask about no dependency whose identity no `[[timber]]`
or `[[git]]` entry names, of the checkout's settings or, with `--base`,
of the base's, and SHALL count those dependencies as having no dependency
channel.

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

The check SHALL exit 0 where every pin it holds to a channel is held by
it or, with `--base`, by the base, none among them included, no
declaration in its scope is unread, and no bolt's channel lands on the
default branch; 1 where any of these is not so; and 2 where it refused
its input.

#### Scenario: Every pin held

- **WHEN** every pin of every dependency that has a dependency channel is held, and every declaration in the check's scope was read
- **THEN** the check exits 0

#### Scenario: One pin refused

- **WHEN** one pin is refused and every other is held
- **THEN** the check exits 1

#### Scenario: One declaration in the check's scope unread

- **WHEN** every pin is held, and one declaration in the check's scope is unread
- **THEN** the check exits 1

#### Scenario: A declaration unread on both sides

- **WHEN** a declaration in the check's scope is unread in the base and in the checkout alike, and the check runs with `--base`
- **THEN** the check exits 1, since it cannot show that the declaration did not move (`a-gate-check-fails-what-it-cannot-read`)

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

### Requirement: A pin that the base holds fails nothing

`headwater check --base <revision>` SHALL give a pin that the base holds
at the same version with its verdict, as held by the base, and SHALL not
fail for it, whether it is refused or unreached. It SHALL hold a pin that
is new or that moved as a check without `--base` does
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: The same refused pin on both sides

- **WHEN** the binding names flume for timber's `stable`, which never held `0.32.0`, the base and the checkout both pin flume at `0.32.0`, and the check runs with `--base`
- **THEN** the pin is given as `refused` with why and as held by the base, and the check exits 0

#### Scenario: Moved to another refused version

- **WHEN** the base pins flume at `0.32.0`, the checkout pins it at `0.33.0`, and `stable` held neither
- **THEN** the pin is given as moved from `0.32.0` and refused, and the check exits 1

#### Scenario: A new refused pin beside one that stood

- **WHEN** the base and the checkout pin flume at the refused `0.32.0`, and the checkout alone declares sluice, at a version its `stable` never held
- **THEN** sluice's pin is new and refused, flume's is held by the base, and the check exits 1

#### Scenario: An unreached pin on both sides

- **WHEN** the base and the checkout both pin flume at `0.31.2`, and nothing answers at timber's address
- **THEN** the pin is given as `unreached` with why and as held by the base, and the check exits 0

#### Scenario: No base named

- **WHEN** the checkout pins flume at the refused `0.32.0`, as its last commit does, and the check runs without `--base`
- **THEN** the pin is refused, the check exits 1, and its JSON has no field of a base

### Requirement: The same version is what the channel is asked about

A pin SHALL be at the same version as one of the base where both give the
same version, for a timber channel, or the same recorded commit, for a
branch. Where either gives neither, the two SHALL be the same only where
their declarations say the same and record the same commit, or both none.

#### Scenario: A branch's commit moved behind the same ref

- **WHEN** schemas is on the branch `stable`, the base locks it at one commit off that branch and the checkout at another, and both name the ref `stable`
- **THEN** the pin is moved, naming the base's commit, and refused

#### Scenario: A pin that names no version on both sides

- **WHEN** sluice is on timber's `stable`, and the base and the checkout both give it at the ref `main` with the same recorded commit
- **THEN** the pin is refused, since it is unknown, and held by the base

#### Scenario: A pin that names no version and moved

- **WHEN** the same declaration records another commit in the checkout than in the base
- **THEN** the pin is moved and refused, and the check fails

### Requirement: Each pin of the base stands for one pin

A pin of the base SHALL stand for one pin of the checkout: the one of the
same dependency at the same location; else, where no pin of the checkout
at its own location is at its version, one of the same dependency at the
same version elsewhere. So a file that is renamed or a line that shifts
makes no pin new, and a second pin at a refused version is new.

#### Scenario: A line that shifts

- **WHEN** a workflow declares an action at a refused pin on line 9 in the base, and on line 12 in the checkout
- **THEN** the pin is held by the base

#### Scenario: A second declaration at the same refused version

- **WHEN** the base pins flume at the refused `0.32.0` in `flake.lock`, and the checkout does too and declares it at `0.32.0` in `mise.toml` as well
- **THEN** the pin in `flake.lock` is held by the base, the one in `mise.toml` is new and refused, and the check exits 1

### Requirement: The base is read from git alone

The check SHALL read the base's files and its settings from the objects
that the clone holds, at the commit that `--base` names. It SHALL check
out nothing, fetch nothing, a partial clone's missing objects included,
and write nothing.

#### Scenario: A checkout with changes

- **WHEN** the checkout holds uncommitted changes and an untracked file, and the check runs with `--base HEAD`
- **THEN** each pin is compared with the one that `HEAD` commits, and the working tree, the index and the refs are as they were

#### Scenario: A checkout in a folder of its repository

- **WHEN** `--repo` names a folder below the root of its repository
- **THEN** the base's files are those of the same folder at the base's commit, at the same locations

### Requirement: A base that git cannot read refuses the check

Where `--base` names no commit that the clone holds, or git cannot give a
file of it that the check reads, the check SHALL ask no channel, say on
standard error which revision could not be read and why, and exit 2.

#### Scenario: A revision the clone does not hold

- **WHEN** the check runs with `--base no-such-branch`
- **THEN** it asks nothing, names `no-such-branch` as a base that it cannot read, prints no pin, and exits 2

#### Scenario: A file of the base that is missing

- **WHEN** the clone holds the base's commit and trees, and not the object of its `flake.lock`
- **THEN** the check names the revision and `flake.lock`, and exits 2

### Requirement: What the base does not let be read makes a pin new

Where a file of the base is there and does not parse, the check SHALL
compare no pin with it, so that the pins it may hold count as new, and
SHALL name it with why. Where that file is the base's
`.config/headwater.toml`, or where the base's `.config` is no folder that
git holds, a link among them, every pin SHALL count as new.

#### Scenario: A lock of the base that does not parse

- **WHEN** the base's `flake.lock` does not parse, and the checkout's pins flume at the refused `0.32.0`
- **THEN** the pin is new and refused, the check names the base's `flake.lock` and why, and it exits 1

#### Scenario: A link in the place of the settings' folder

- **WHEN** the base commits `.config` as a symbolic link, and the base and the checkout pin flume at the refused `0.32.0`
- **THEN** the check names the base's `.config/headwater.toml` and that `.config` is not a folder, gives flume's pin as new, and exits 1

#### Scenario: Settings of the base that are refused

- **WHEN** the base's `.config/headwater.toml` is refused, the checkout mends it, and every pin is held by its channel
- **THEN** the check names the base's file and why, gives each pin as new, and exits 0

### Requirement: A pin whose channel the change moves is new

Where the base's settings and the checkout's name different dependency
channels for a dependency, each pin of it that the base holds at the same
version SHALL count as new, naming both channels, and SHALL be held to
the checkout's. A pin of it that moved SHALL stay moved, naming both
channels too. A dependency for which the base names no channel SHALL be
no such case.

#### Scenario: The channel moved beside a standing pin

- **WHEN** the base and the checkout pin flume at `0.32.0`, the base names it for `beta`, and the checkout names it for `stable`, which never held `0.32.0`
- **THEN** the pin is new, naming that the change moves its channel from `timber beta` to `timber stable`, and refused, and the check exits 1

#### Scenario: A closer entry is taken out

- **WHEN** the base names flume outright for `beta` and the prefix `pkg:github/boomdrivedev/` for `stable`, and the checkout drops the outright entry
- **THEN** each pin of flume is new, its channel moved from `timber beta` to `timber stable`

#### Scenario: The first settings file

- **WHEN** the base has no `.config/headwater.toml`, the checkout names flume for `stable`, and both pin flume at the refused `0.32.0`
- **THEN** the pin is refused and held by the base, and the check exits 0

### Requirement: A producer taken out is held to the base's channel

With `--base`, each pin of a dependency for which the base's settings
name a dependency channel and the checkout's name none SHALL be held to
the base's channel, naming that the change takes the producer out, and
SHALL count as new where the base holds it at the same version. An unread declaration SHALL be in the check's scope where
an entry of the base's settings, too, would put it there.

#### Scenario: A refused pin whose producer is taken out

- **WHEN** the base names flume for `stable`, which never held `0.32.0`, both pin flume at `0.32.0`, and the checkout's settings name flume nowhere
- **THEN** the pin is refused by `stable`, naming that the change takes flume out of the settings, and the check exits 1

#### Scenario: A held pin whose producer is taken out

- **WHEN** the same change is made where `stable` held flume's pin
- **THEN** the check names that the change takes flume out, and exits 0

#### Scenario: An archive of a component taken out

- **WHEN** the base names a tool with its `component` for `stable`, `flake.lock` takes the component's archive at a version that `stable` never held, and the checkout drops the entry
- **THEN** the archive is still read as a pin of the tool, and is refused by `stable`

### Requirement: A producer leaves the settings with its pins

A pin that fails under a producer that the change takes out SHALL say to
move or take out the pin first, then the entry, whether it is refused or
its channel cannot be asked. Where the change takes out the entry and
every pin of the producer, the check SHALL ask nothing about it and SHALL
not fail for it.

#### Scenario: The channel cannot be asked

- **WHEN** the base names flume for `stable`, the checkout's settings name it nowhere and pin it at `0.31.2`, and nothing answers at timber's address
- **THEN** the pin is unreached, saying to move or take out the pin first, then its entry in `.config/headwater.toml`, and the check exits 1

#### Scenario: The entry and every pin at once

- **WHEN** the change takes out flume's entry and each of its pins, and nothing answers at timber's address
- **THEN** no channel is asked about flume, and the check exits 0

### Requirement: A dependency description taken out is still read

Where the base has settings and the checkout's bind a dependency
description no more that the base's bound, the check with `--base` SHALL
read the checkout with that description too, and SHALL name it as taken
out.

#### Scenario: The lock's description dropped beside a refused pin

- **WHEN** the base's settings name the descriptions `nix-flake` and `cargo`, the checkout's name `cargo` alone, and the checkout moves flume in `flake.lock` to a version that `stable` never held
- **THEN** the check names `nix-flake` as taken out, gives flume's pin as moved and refused, and exits 1

### Requirement: The answer names each change of the settings

With `--base`, the check SHALL give each dependency of the checkout whose
channel the change moves or takes out, with the channel of the base and
the one of the checkout or none, and each dependency description taken
out, in its text after the pins and in its JSON. Such a change alone
SHALL not fail the check.

#### Scenario: A channel moved to one that holds the pin

- **WHEN** the base names flume for `stable`, the checkout for `alpha/x`, and `alpha/x` held flume's pin and `stable` did not
- **THEN** the pin is new and held, the text says that the change moves flume from `timber stable` to `timber alpha/x`, and the check exits 0

### Requirement: The JSON says how each pin stands to the base

With `--base`, the JSON SHALL give the revision named and its commit, and
for each pin whether it is `new`, `moved` with the base's pin and commit,
or `held_by_base`, the change of the settings that makes it new where one
does, and whether it fails the check; and among the counts, how many
pins refused or unreached the base holds.

#### Scenario: One pin of each kind

- **WHEN** `headwater check --json --base main` runs where flume's refused pin is held by the base, sluice's moved and schemas' is new
- **THEN** the document names `main` and its commit, gives `held_by_base` for flume with `fails` false, `moved` for sluice with the version it came from, and `new` for schemas, and counts one pin that the base holds

### Requirement: The text gives the pins that fail first

The text SHALL give first the pins that fail the check, then those that
are refused or unreached and held by the base, then the others, each part
in the order of the reading. With `--base`, each pin's line SHALL say
that the pin is new, moved from which version or commit, or held by the
base, and the last line SHALL count the refused or unreached pins that
the base holds.

#### Scenario: A held pin read before a refused one

- **WHEN** schemas' pin is held and read first, and flume's is refused, and the check runs without `--base`
- **THEN** the text gives flume's line before schemas' line

#### Scenario: All three parts

- **WHEN** the check runs with `--base`, and it reads a held pin, a refused pin that the base holds and a new refused pin, in that order
- **THEN** the text gives the new refused pin, then the one that the base holds, then the held one, and its last line counts two refused and one of them held by the base
