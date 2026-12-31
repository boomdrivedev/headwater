# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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

### Requirement: The exit says whether every pin is held

The check SHALL exit 0 where every pin it holds to a channel is held by
it or, with `--base`, by the base, none among them included, and no
declaration in its scope is unread; 1 where any other pin is refused or
unreached, or any declaration in its scope is unread; and 2 where it
refused its input.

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
