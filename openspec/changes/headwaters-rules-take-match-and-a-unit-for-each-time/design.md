# Design

## Context

See proposal.md for the motivation. Facts were read on 24 December 2026: headwater's main at `53b67217`, and `bolt/bumps-never-go-in-circles` at `d2ddbf04`. **Lines of headwater are the bolt's**, unless a line says otherwise.

That bolt decides where this change starts:

- It wrote the timber lookup again. headwater no longer reads `status.json` over HTTP, so `refused` at `timber.rs:342` of main is gone. It asks the question `versions` on timber's socket, and one function, `ok` (`crates/headwater-lookups/src/timber.rs:429`), reads every answer and every part of one. `notes_of` (`:462`) also looks at the word `absent` itself (`:470`).
- It changed neither `rules.toml`, `config.rs`, `Cargo.toml` nor the specs `tiers-declaration`, `scan-report` and `drive-store`.

**The build starts once that bolt is on main and this bolt has taken main.** Where `timber.rs` holds no `VersionsSource`, the builder stops short: a reader of the old lookup would be thrown away. This change's deltas archive on the specs of either state. That is why `timber-lookup` gets added requirements and no modified one.

Plans of other repositories, each read whole, none built:

| Plan | Read at | What it gives |
|---|---|---|
| weir `each-condition-is-written-under-match` | `4eb0c759` | `Policy::read` reads `match` alone, and refuses `when` with the words to write |
| weir `weir-reads-a-length-of-time-for-every-tool` | `7ee36d4c` | the crate `weir-duration`: `parse_duration`, `DurationOptions` |
| timber `timber-prints-each-error-in-one-form` | `288682eea` | the new form of an error, `moved_at` as text in UTC, and protocol 10 for both. Protocol 9 is another change's |
| millpond `millponds-settings-take-match-and-a-unit-for-each-time` | its place, uncommitted | the same move of weir's pin |

Claims this design relies on, beside the three of the proposal:

- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`: no code reads an old condition or an old cadence.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: headwater keeps no reader of a length of time.
- `absent-refused-and-unreadable-are-three-answers@828b967a760f`: the source's own words arrive unchanged.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: the table `tests/cases/tiers-declaration/`.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`.

## Goals / Non-Goals

**Goals:**

- Each default rule matches exactly the captures that it matches today.
- headwater reads timber's errors and moments the same before, during and after timber's change.
- A write to the store holds every property that it was given, or is refused.
- A bump moves nothing where it could not read what it rests on.
- The pin of weir moves with no new behaviour but what this change names.

**Non-Goals:**

- Any behaviour that the newer weir makes possible, such as a source's trigger.
- A translation of the old rules in a drive's settings.

## Decisions

### 1. The five rules, one table each

| Rule | `match` |
|---|---|
| `release-advisory-bump` | `source = "release"`, `level = ["patch", "minor"]`, `advisories = { exists = true }`, `not = { advisories = [the four words] }` |
| `release-advisory` | the same with no `level` |
| `release-channel-bump` | `source = "release"`, `level = ["patch", "minor"]`, `lookup = "timber"` |
| `release-bump` | `source = "release"`, `level = ["patch", "minor"]` |
| `release-to-a-person` | `source = "release"` |

The four words are `none`, `unread`, `known to no lookup` and `pin unknown`, as today. Several keys of one table hold together, so no rule needs `all`. The rules' order, names, outcomes, priorities and windows stay, and so does `<repository>`. The bolt's test `default_rules_send_every_capture` runs over every level, every form of advisories and three forms of lookup. It passes unchanged, which shows that nothing else moved.

The file's first comment says that a policy reads `match`, and what a drive that copied the older rules does: copy these again.

*Not taken:* `all = [...]` as a direct copy of today's shape. It says the same in more words.

### 2. weir's pin moves once, and is a step of its own

Every weir crate in `Cargo.toml` moves to one revision of weir's main that holds both readers, and `weir-duration` joins them. That revision is `36a474cb`, weir v0.11.0, the first that holds both, and the one that millpond takes. `weir-git-tree` alone stays at `b3a12ed0`, weir v0.13.0, since `36a474cb` holds no such crate. `weir-capture` hands on `weir-policy`'s types, so `weir-policy` cannot move alone without two copies of it in one build. LiveStore's crates move from `fc59ceea` to the revision that weir names there, `edeedc8a` at weir's `3577fc4c`.

What weir changed between `d9d6029e` and `3577fc4c` that reaches headwater:

| weir | What it asks of headwater |
|---|---|
| `b946f57c`, `4f7c2766` | `crates/headwater-store/src/events/` is written again by weir's generator. `Spoken` holds `names` in place of `versions` (`open.rs:171`), so `SPOKEN` (`lib.rs:25`) becomes `SPEAKS`, `v1.Scanned` and `v1.Acknowledged`, each by its type's own name |
| `01d7ebdf` and the breaking commits of `weir-resident` | `KeyStore::read` takes a halt and gives a future, and `credential_store` takes its caller's child call, which `weir_resident`'s `Children` is. `HostCredentials` (`open.rs:182`) and the tests' `NoKey` (`drive_store.rs:468`) follow. Each command makes a runtime for each read or write of the store, and a child lives on its runtime, so the children belong to one opening of the store. A read that hangs ends, its record gone from `children/`, before the command goes on |
| `249ba91b` | `Completion` holds `not_taken`; the adapter gives none (`plugins/boomdrive/src/lib.rs:69`) |
| `d957b699`, `3c909a05`, `ba80f39e` | A kind that holds `conversation`, `proposes`, `wait` or `ending`, or the deliverable `plan`, is refused. `headwater/bump@2` holds none, and the plugin's tests of the kind show that it still reads |
| `730a8f64` | The host's calls go to `/host/v4/`, which the cloud in production must serve |

`headwater-reads-each-follow-its-source-names` (`fa875a5a`) also moves the pin, to the older `be46d1ee`. Whichever is built second starts from what the first left:

- The pin holds both readers already: task 1.1 adds `weir-duration` alone.
- The pin moved to an earlier revision: it moves on from there, and only what is new is followed.
- `drive-store` holds "names of the events" already: that delta is taken out of this change.

*Not taken:* `b3a12ed0` for every crate, which would leave one revision. It moves the host's calls to the cloud to version 7 and adds a drive's registry to an open store, and nothing here needs either. *Not taken:* a pin of weir's bolt. A revision that main does not hold can go away.

### 3. A cadence is read by weir's reader, at least an hour

```rust
const CADENCE: DurationOptions = DurationOptions::new().min(Duration::from_secs(3600));
```

`length` (`crates/headwater-core/src/config.rs:633`) goes. `Config::parse` hands each cadence to `parse_duration`, and puts the table and the key before weir's words. `ConfigError` puts the file before both.

| Written | Refusal, after `.config/headwater.toml: ` |
|---|---|
| `cadence = "weekly"` | `` [tiers.favorites] cadence: `weekly` is not a whole number and one unit, `s`, `m`, `h`, `d` or `w`: write one such as `90m` `` |
| `cadence = "1d12h"` | `` [tiers.slow] cadence: `1d12h` has more than one part: write `36h` `` |
| `cadence = 7` | `` [default] cadence: `7` has no unit: write `7h`, `7d` or `7w`, in quotes `` |
| `cadence = "30m"` | `` [tiers.favorites] cadence: `30m` is under the least time, `1h`: write `1h` or more `` |
| `cadence = true` | `` [tiers.favorites] cadence: is not a length of time: write a whole number and one unit in quotes, such as `"1d"` `` |

- All but the last hold weir's words, and the answer files take them as weir built them.
- The least is an hour because record 0005 found that a finer one asks a source again for nothing. The accepted rule lets a key set a least time that its refusal names. `0d` is refused by it, as today. There is no greatest, as today.
- `suggest_seconds` is not set: a cadence never counted seconds.
- A TOML value that is no text has to reach `Config::parse`, which knows the tier. So the two `cadence` fields read a text, an integer or the name of another type, and `Config::parse` words each refusal. The `, in quotes` is headwater's own addition for an integer, as weir's plan asks of its callers.
- A tier's name that TOML would quote is quoted in the path.
- `Config::cadence` still gives the text as written, and `Config::cadence_length` a `time::Duration`, so `held.rs:925` does not change. weir's longest time is `i64::MAX` seconds, which `time::Duration` holds.
- What a refused file does stays: the checkout is read as if it held none, and the report names the file with the refusal.

It is the only length of time in headwater's settings. The adapter's configuration (`plugins/boomdrive/config.schema.json`) and the commands' flags hold none, and `window` in a rule is a cron line.

A new record in `docs/adr/`, at the next free number, says this and supersedes `0005-a-cadence-is-a-whole-number-of-hours-days-or-weeks.md`, as record 0008 does 0006.

*Not taken:* no least time, which a cadence of `1s` would turn into a scan at every run. *Not taken:* the name `interval`, which the first reading of the formats offered and no accepted rule asks for.

### 4. The scan's JSON says seconds in the field's name

`TierReport` (`crates/headwater-core/src/report.rs:125`) gives `cadence_seconds`, by the accepted rule's line on JSON: "a length of time is a number, and its field names the unit". The text form still prints the spelling, so the report keeps it and leaves it out of the JSON. The doc of `Report` says that the form only ever gains fields. This change takes one field away, so the doc makes the promise from this version on.

No program of ours reads the field. A search of `cadence`, `newest_scan` and `last_complete_scan` in the repositories listed below found none.

*Not taken:* both fields side by side, since the accepted rule names a text there as wrong and no reader needs it.

### 5. One function reads an error of timber in both forms

`ok` answers with the value, or with an error that holds its kind and its words. It tells the forms apart by the key that is there:

1. An object under `error`: the new form. `kind` and `message` have to be texts. The words are `<kind>: <message>`, the message byte for byte, then `` ; next: `<command>` `` for each command of `next`. Any other member is passed over. A `kind` that is not known is an error like any other.
2. An `error` that is there and is no such object, `null` among them: of no form headwater reads, with the whole answer, whatever stands beside it. An `answer` of `ok` beside it is never read, since a lost error would then be a value, and for `breaking` a "no breaking change".
3. No `error`, and `answer`: today's form, read as today.
4. Neither: of no form headwater reads, with the whole answer.

`notes_of` asks the error for its kind, so `absent` in either form is "timber holds no notes of it". `breaks`, which reads a version's `breaking`, asks it too: `absent` says nothing of the version, and `unreadable` or any other kind leaves the version unread, which holds the release back. `HostTimber` asks for `unreadable` and the event's number in the words, which end a run's questions. Nothing else in the lookup looks at `answer`.

`PROTOCOL` stays 8, the least that the lookup takes. timber's plan makes it 10 with the errors' form, and `spoken` (`timber.rs`) takes 8 or later. Of the value of an answer that is one, only `moved_at` changes there (decision 6).

The arm for today's form carries a comment that says when it goes: once no computer runs a timber of a protocol before 10. That is a change of its own, which takes out the arm for a number of decision 6 with it, and then raises `PROTOCOL` to 10.

This departs from "each tool reads only the newest format" on purpose: headwater and timber are two programs on a computer, and headwater comes first. Without it, headwater would not go wrong. It would read each new error as of no form, and print the whole JSON as the reason.

Record 0025, the bolt's own on the versions question, gains a part that says this.

*Not taken:* choosing the form by the protocol's number. The key that is there says it already, and a test answer has no protocol. *Not taken:* reading `why`, `what` and `said` from the new form. `message` holds them all.

### 6. One function reads a moment of timber in both forms

`moment` (`crates/headwater-lookups/src/timber.rs`) reads each `moved_at`, for `head_of` and for `held`, and gives a `time::OffsetDateTime`:

1. A text: RFC 3339 in UTC, the form of timber's protocol 10, by the accepted rule `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`.
2. Anything else: a whole number of seconds since the Unix epoch, the form of a timber before protocol 10. **This arm goes** once no computer runs one, with the arm of decision 5.

A head in one form and a move in the other are then equal where they are one moment. `held` finds the head's own move by that, and orders the moves by it. A text that is no moment, or one in another offset than UTC, is what a missing `moved_at` is today: the answer is of no form headwater reads, and says which head or move gave it.

*Not taken:* the text turned into seconds. A moment with a fraction would be another one. *Not taken:* a text in any offset. The rule gives one form, and a timber that prints another has a fault to show.

### 7. A write is held to its version before it is read

`input` (`crates/headwater-store/src/drive_store.rs`) gives an event's JSON to the generated `check`, and then to `Event::read`. weir's reader leaves out a property that the version lacks, at any depth, which is right for an event that a store gave and wrong for one that is about to be written: the property would be lost with nothing said. `check` refuses it, as weir's generated text asks of a writer, and the refusal is `<name> is refused: <weir's words>`, the words that the older pin gave. Each read stays as it is.

*Not taken:* a comparison of the JSON before and after the read. It says the same with a second rule of our own.

### 8. An unread binding refuses a bump, and an unread declaration keeps its dependency

A bump goes by its binding, which names the channel that a dependency follows, and by every declaration of a dependency that it moves, whose oldest pin is the dependency's. `read_repository` passes over what it cannot read, for a scan to report. A bump that did so would move a pin past its channel, or leave one of its pins behind.

**The binding.** `headwater_boomdrive::bump::read` gives a bump its reading, or refuses the whole of it, since no channel is then known. The refusal is that of `check`: exit 2, on the bump's own line `refused`, with the file, the table and the key, nothing moved and no channel asked. The kind's prompt for exit 2 sends it to the drive's ops already. The file is missing only where nothing stands at its path. A link to nothing there, or at `.config`, is refused, since what it named may hold a channel.

**A declaration.** `may_declare` says whether an unread declaration may be one of a dependency named:

| Left unread | It may declare the dependency |
|---|---|
| a whole file: a `package.json`, `Cargo.toml`, `pyproject.toml`, `go.mod`, `mise.toml`, `flake.lock`, `devenv.lock` or the watch list, that does not parse or whose entries are passed over | where the file can declare its Package URL type: `mise.toml` and the watch list any, each other its ecosystem's own, and `github` beside it for npm, Python and Cargo |
| one declaration whose address names a repository | where that is the dependency's |
| one declaration with no address, or one that names no repository, such as `catalog:` | where its entry has the dependency's name, Python's names compared as Python does |
| a line with no entry and no address, such as `FROM $BASE` | never: nothing says what it declares |

That dependency alone is not moved, with each such place and its reason in its line, at exit 1, as any other that could not be moved. No channel is asked about it. Every other dependency of the bump goes on, and the agent that exit 1 brings moves this one by hand or stops short. So no second pin is left behind in silence, and one entry never costs a day's bump.

**What `may_declare` cannot tell.** An entry can hold a dependency under another name, and an address can name no repository that headwater can tell. So the bump prints each other declaration that the reading gives as unread, one line each, where it can declare the type of a dependency named: `unread package.json#/dependencies/left-pad (npm): <reason>`. The lines stand before the bump's report and change no exit.

**After the moves.** A dependency's move is none where something is unread that was read before it. `newly_unread` compares the two readings. A file, and an entry that has a name, is compared by that name. A move can shift a line, and a lock can name a node anew, so a line or a lock's node is compared by the count of its reason in its file: a file may hold no more of one reason after the moves than before. The binding is read again too.

This speaks of what the reading gives as unread. What the reading itself passes over with nothing said, such as a `mise.toml` with no rights, is the same for a scan and a check, and is no part of this change.

On a clone of boomdrive-cloud's main at `14df96a7da`, a bump of all 56 of its dependencies ends at exit 1 with none moved and 62 lines `unread`. The program that this computer has installed, built from `33a74a4e`, an older commit of main, ends the same way with no such line. 33 of the 56 are named for an entry at `catalog:`. Of those, 31 ran a move at the root before and failed, and two had an unknown pin. The other 23 end as they did. Both runs had an `npm` that writes the version into the root's `package.json` and nothing else, so no run asked a registry.

The reading comes after the base's revision is merged, where Flume names one, since that revision can hold the mended file. The merge then stays on the branch.

`headwater bump` takes no `--json`: its answer is text at every end, and this change gives it none. `scan`, `capture` and `check` read as before.

*Not taken:* the whole bump refused for a declaration. In a repository that declares its packages at `catalog:`, that would stop every bump that gathers one of them with others. *Not taken:* a refusal for any unread declaration, as `check` fails for. One line `FROM $BASE` would then stop every bump of its repository for good. *Not taken:* the bump going on with an unread binding, each dependency at exit 1. The kind's agent would then move it by hand, past a channel that no one could read.

## Who writes and who reads each form

Read at each repository's `origin/main` on 24 December 2026.

### A rule's condition

| Repository | What | Lines |
|---|---|---|
| headwater | writes: the default rules, which a person copies into a drive's settings | `plugins/boomdrive/rules.toml:12`, `:33`, `:53`, `:67`, `:82`, each with its table |
| headwater | writes and reads in a test | `plugins/boomdrive/tests/rules.rs:84` |
| headwater | shows it | `site/src/content/docs/how-it-fits.mdx:209` and `:219`, each with its table. The `when` of `:157` to `:181` is a statechart's guard and stays |
| weir | reads: `weir-policy` | its own plan |
| millpond (`4ee73b8`) | reads a drive's settings | its own plan |
| boomdrive (`ae5227a35`) | copies the plugin whole into the set, and reads no rule | `flake.nix:389-390`, the tag, and the comment above it; `flake.lock`; `nix/packages/headwater-git-crates.nix:11-18`, both revisions and hashes, and in its list a line for each weir crate that is new in headwater's `Cargo.lock`, `weir-duration-0.0.0` among them |
| boomdrive-cloud (`fb52d63d8c`) | shows millpond's settings | `packages/store-tables/src/millpond-examples.ts:94`, which millpond's plan names |

### A cadence

| Repository | What | Lines |
|---|---|---|
| headwater | reads | `crates/headwater-core/src/config.rs:447-460`, `:559` and `:633` (the same on main and in the bolt); its JSON at `report.rs:125` and `:383` |
| headwater | shows it | `site/src/content/docs/how-it-works.mdx:100-103` |
| every other repository of ours | none holds a `.config/headwater.toml` on its main | none |
| blueprints | the older statement, C.7, gives a cadence no units | none |

No test drive, action or module for Nix holds a cadence, and no store of headwater's records one.

### An error of timber

timber writes it. headwater reads it at the lines of decision 5, and its tests hold today's form in `crates/headwater-lookups/tests/lookups.rs:215` and `:279`, in `tests/answers/timber-versions-chain.json:51`, `:78` and `:105`, and in the tests of `timber.rs` at `:693`, `:705`, `:710` and `:815`. They stay, as the proof of today's form. The other readers, timber-action and timber's plugin for herdr, are in timber's plan. That plan names headwater's lines of main, before the bolt.

## The order

1. `bolt/bumps-never-go-in-circles` lands on headwater's main, and this bolt takes main.
2. weir's main holds both readers. A Rust tool needs no more published than that.
3. This change is built and lands, and timber's publish names headwater's version. Nothing that runs changes.
4. The cloud in production serves the host calls that the new `weir-attach` speaks.
5. boomdrive's set takes this headwater together with the millpond that reads `match`, or after that millpond, never before it: that millpond's older self refuses the new rules.
6. A drive that copied the older rules into its settings copies the new ones as that set reaches its computers. millpond's plan says how, and what it found in the stores.
7. The timber that prints the new form reaches a computer only after this headwater has. One set that carries both is enough on a computer, since a headwater command starts anew each time.
8. The two arms for timber's older forms, of an error and of a moment, go by a later change.

No record changes, so the cloud has no other step. To go back, the set returns to the headwater before, and with it to a timber that prints today's form. A `.config/headwater.toml` that writes `s` or `m` then has to change too.

## Risks / Trade-offs

- [weir's pin brings some 180 commits] → Tasks 1.1 to 1.3 follow them alone, each with the tests of its part, before any form changes.
- [A person copies the new rules into a drive whose millpond is older] → That millpond refuses the policy, runs no rule and loses no signal. The comment at the top of `rules.toml` says what the rules need.
- [weir's words change in its build] → The answer files take them as built. The specs hold only what each refusal must name.
- [A message of several lines reaches the text report] → It is printed as it came, as `said` is today.
- [A failure that was recorded in today's words is recorded once more in the new ones] → One event for each package that timber fails at the switch.

## Left for the planner

- **headwater's own errors with `--json`**, and that `bump` takes no `--json`. `every-tool-prints-an-error-in-one-json-form@964c1dff6018` binds headwater, and `scan`, `ack` and `check` print an error as text on standard error, with `--json` too (`crates/headwater-command/src/`). This unit names only the reading of timber's errors, and no unit found in the milestone's lists covers the printing.
- **`cadence_seconds`** goes past the unit's words, "in its settings", by the accepted rule's own line on JSON (decision 4). It is task 2.2 alone, and can be taken out with its delta of `scan-report`.

## What a builder checks again

- That `crates/headwater-lookups/src/timber.rs` holds `VersionsSource` and `ok`, and that nothing but `ok` and `notes_of` looks at `answer`: `git grep -n '"answer"' crates/*/src`.
- That weir's main holds `parse_duration` with `DurationOptions::min`, and a `Policy::read` that reads `match`. Where either is missing, stop short. Take the names and the words as they were built.
- Which revision `Cargo.toml` pins (decision 2), which breaking commits of weir came after `3577fc4c`, and the revision of LiveStore that weir names at the new pin.
- timber's form as it was built, where it was: `error` with `kind`, `message` and `next`, for the whole answer, for a head, for notes and for `breaking`, and a value of an answer that is one in which `moved_at` alone changed.
- Each line of headwater named above, and that `git grep -nE 'fact = "|when = \{ (all|fact)' -- plugins site` finds no other rule. A statechart's guard is no rule.
- The number of cases that `tiers_declaration.rs` counts, 14 at the reading.
- The next free number in `docs/adr/`, 0028 after the bolt.
- That still no repository holds a `.config/headwater.toml`, and that no program reads `cadence` from headwater's JSON.
- That `strsim`, which `weir-policy` brings, passes `root:licenses` (MIT at the reading).
