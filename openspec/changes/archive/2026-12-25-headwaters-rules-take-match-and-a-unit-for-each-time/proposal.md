# Proposal

## New names

- `match`: the key of a rule that holds its condition, a table of facts and the values they must have.
- `cadence_seconds`: the field of a scan's JSON that gives a tier's cadence as a number of seconds.
- `error`: the object that a tool prints with `--json` where it has no answer.
- `kind`: the fixed word in `error` that names the error for a program.
- `message`: the reason in `error`, for a person to read.
- `next`: the commands in `error` that help, an empty list where none does.
- `SPEAKS`: the Rust list of the names of the events that headwater commits, which weir asks for in place of version numbers.

`match`, `error`, `kind`, `message` and `next` are the accepted rules' names, and headwater reads the last four and prints none. `cadence` keeps its name.

## Why

headwater's default rules spell a condition in a long form that no other file will use, a tier's cadence takes three units of the five that every other tool takes, and timber is about to print its errors in a new form. The accepted rules `every-condition-is-a-match-in-one-form@ec5a9547e673`, `a-length-of-time-is-a-whole-number-and-one-unit@90e119624628` and `every-tool-prints-an-error-in-one-json-form@964c1dff6018` give each one form, and it has to settle now, while no outside account holds data.

## What Changes

- **BREAKING** Each of the plugin's default rules writes its condition under `match`, such as `match = { source = "release", level = ["patch", "minor"] }`. What each rule matches stays.
- **BREAKING** A cadence is read by weir's one reader of a length of time: a whole number and one of `s`, `m`, `h`, `d` or `w`, at least `1h`. Each cadence that reads today still reads, and `90m` now does too. A refusal names the table and the key, and says what to write.
- **BREAKING** `headwater scan --json` gives `cadence_seconds` in place of `cadence`, since a length of time in JSON is a number whose field names its unit. The text keeps `cadence 1d`.
- headwater reads an error of timber in the tools' one form beside today's, for a whole answer, for a channel's head, for a version's notes and for whether a version holds a breaking change.
- headwater reads the moment of a channel's move as text in UTC beside a number of seconds, since timber's next protocol prints it so. The two compare as one moment.
- An `error` of timber that is no object is an error of no known form, whatever stands beside it.
- An event is held to its version before it is written, so a property that the version lacks is refused, and never dropped.
- `headwater bump` is refused, at exit 2, where `.config/headwater.toml` cannot be read. It said nothing of it before, and could move a tool past its channel.
- `headwater bump` does not move a dependency that an unread declaration may declare, at exit 1, and moves every other. It names each other unread declaration of a type that it moves, and takes no move that leaves unread what was read before it.
- headwater takes the weir that holds the two readers. That weir asks for the names of the events that a store commits, in place of version numbers.
- The site shows the new forms.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `default-rules`: each rule's condition is under `match`.
- `tiers-declaration`: a cadence is a whole number and one of five units, at least an hour, and its refusal says what to write.
- `scan-report`: the JSON gives a tier's cadence in seconds.
- `timber-lookup`: an error of timber, and the moment of a move, are read in both forms.
- `drive-store`: headwater lists the events that it commits by name, and holds each whole to its version before it writes it.
- `release-bumps`: a bump is refused where its binding cannot be read, and says of each declaration that it cannot read what that keeps back.

## Out of scope

- **The end of today's form of timber's errors and moments.** It goes by a later change, once no computer runs a timber that prints it.
- **headwater's own errors with `--json`**, which it prints as text. The same accepted rule binds them, and no planned change covers them. It waits for a change of its own (design, "Left for the planner").
- **The key `when` in the kind `headwater/bump`.** It is the guard of a statechart, which keeps its own form.
- **`<repository>` in the default rules**, and renaming `cadence`. No accepted rule asks for either.
- **The refusal of a key that `.config/headwater.toml` does not know.** It is refused today, and its words are another rule's.

## Impact

- Code: `plugins/boomdrive/rules.toml` and the plugin's tests; the tiers declaration and the report in `headwater-core`; the timber lookup in `headwater-lookups`; the opening of the store and the write of an event in `headwater-store`; the bump in `plugins/boomdrive`, and its command.
- Dependencies: every weir crate moves to one revision of weir's main that holds both readers, `weir-duration` joins them, and LiveStore's crates move to the revision that weir names there.
- Needs first: `bolt/bumps-never-go-in-circles` on main and in this bolt, since it rewrote the timber lookup, and both weir changes on weir's main.
- Data: no record changes. A drive that copied the old rules into its settings copies the new ones once its millpond reads them.
- Other repositories: the design names each file, its lines and the order.
