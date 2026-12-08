## Context

See proposal.md for why. What the design rests on:

- **The capture.** Each offer's facts hold the release's `identity`,
  `version`, `pin`, `level` and `advisories`, and its `move` where an
  ecosystem spells one (release-captures spec). The change
  `headwater-names-each-step-by-hand-since-the-pin` adds `host-steps`:
  `none`, `unread`, or the steps that the notes of each release from the
  pin up to it name.
- **millpond's send.** A rule that names a kind launches it with `flume
  launch --kind <kind> --repository <repository> --params-file <file>`,
  the file a JSON list of each signal's stated facts in event-time order
  (millpond's rule-sends spec). A rule is read by weir's policy crate:
  `name`, `when`, one of `kind` with `repository`, `person` or `drop`,
  `priority` of `low`, `normal`, `elevated`, `high` or `urgent`, and a
  five-field cron `window`. The first rule whose match holds gives the
  move.
- **Flume's command stage.** A state whose `machine` is `command` runs
  one declared command in the place, `{{params}}` filled with the path of
  the place's parameters file. A program word with no `/` is found by
  name in the host user's login environment. The run passes once it
  exits 0 with a commit made since it started, and fails otherwise; a
  `{ final = "failed" }` transition takes the failure to a stage of
  agents, whose sessions start with the failure's words, which name the
  exit and the output's path and never the output. A final state may read
  `place.submission` and take a failed submission back to a stage.
- **Flume's packages.** A source's `kinds_dir` holds packages at
  `<name>@<version>/`, each `kind.toml` declaring one kind, every part
  inside the package. Boomdrive's set gives Flume the source `headwater`
  with the plugin's `kinds/` folder, and locks no kind.
- **The core.** `read_repository` reads a checkout's declarations with
  no lookup. A `Dependency` gives its identity, its declarations, its
  `pin()` and its `rules()`; `Rules` gives `reads`, `order` and `inside`;
  `describe_move` spells one declaration's move to a version. The plugin's
  `moves` already joins these for a capture.

## Goals / Non-Goals

**Goals:**

- One kind and one command move any ecosystem's pin that headwater
  spells a move for, with no script of a repository's own.
- A place lands with no agent only where every dependency moved and no
  release since the pin asks a host for a step by hand.
- The bump runs nothing on a host that headwater did not spell from the
  repository the place holds.
- The default rules read as weir reads a policy, and a drive's policy
  takes them by replacing one word.

**Non-Goals:**

- The core gains no act: it still reads, spells and reports. The bump's
  logic is the plugin's.
- No new seam and no fake. The bump's effects are git and the system
  shell, run in a scratch repository by its seam tests.

## Decisions

### D1. The bump is the plugin's logic, carried by `headwater bump`

`plugins/boomdrive/src/bump.rs` holds the bump: it reads the parameters,
plans each dependency's move from a `Reading`, runs the plan in the
checkout, and gives the exit. `crates/headwater/src/main.rs` gains the
subcommand `bump`, `headwater bump [--repo <dir>] <params>`, which calls
it, as `capture` calls the plugin's `run`. The kind's command names the
program `headwater` by name, so Flume finds the headwater that the host
installs. The set installs that headwater beside the plugin, of one
release.

- Not taken: a script file in the package, such as `bin/bump`. It would
  spell each ecosystem's move a second time outside the core, and need a
  shell project of its own.
- Not taken: a second program, `headwater-bump`. The flake builds the
  package `headwater` alone, and the set installs it alone, so both would
  change for no gain.

### D2. The bump spells its own move and runs no text of the parameters

For each dependency, the bump finds it in the place's checkout by its
identity, and spells the move to its release from the checkout's
declarations, as the capture's `moves` does, the range mark of each
declaration from `Rules::inside` over the declaration's range. It never
reads the `move` fact.

- Why: the parameters come from the drive's inbox, which syncs through
  the cloud, so text in them is no program a host should run. The pin can
  also move between the capture and the bump, and a move can name the
  pin, as a flake input's edit names its ref. The checkout the place
  holds is the one the move changes.
- Not taken: run the `move` fact through a shell. It runs text from a
  synced store as a program.
- Not taken: spell the move and refuse it where it differs from the
  `move` fact. A pin moved since the capture changes a flake input's move,
  so a sound move would be refused.

A release's `version` is refused unless it holds only ASCII letters,
digits, `.`, `+`, `-`, `_` and `~`. Each ecosystem's version grammar
fits in that alphabet, and a shell reads no character of it, so a move
that holds the version holds nothing the shell runs but headwater's own
words.

### D3. A plan, then a run

The bump has three parts, so its logic is tested as units
(`logic-is-tested-as-units-and-few-tests-run-the-binary`):

```
Params::read(&str) -> Result<Params, Refusal>      // the parameters, or the field refused
plan(&Params, &Reading) -> Plan                    // what each dependency gets, no process
run(&Plan, &Path, &mut dyn Write) -> Ended         // sh and git in the checkout
```

- `Params` holds each release's `identity`, `version` and `Steps`,
  which is `None`, `Unread` or `Named(Vec<String>)`, `Unread` where
  `host-steps` is absent. weir spells a fact of one value as the value,
  and millpond's parameters are each capture's facts as weir spells them,
  so one step comes as its text: a text other than `none` and `unread`
  is `Named` of that one step. A refusal names `params`, `params[<n>]` or
  `params[<n>].<field>`, and why.
- Not taken: refuse a `host-steps` that is a text other than `none` and
  `unread`. Every item whose release names one step would be refused
  whole.
- `plan` groups the releases by identity, in the order of each identity's
  first release, keeps the newest by the dependency's `rules().order`,
  the later in the list where two are not ordered, and gives each one a
  `Planned`: its identity, its name (its first declaration's label, else
  the identity's name), its pin, its release, its `Steps`, and one of
  `Move(Vec<String>)`, `Met`, or `Cannot(String)`, the last for a
  dependency declared nowhere, a pin unknown, a release not ordered
  against the pin, or a declaration that spells no move.
- `run` refuses a checkout whose tracked files hold changes
  (`git status --porcelain --untracked-files=no`), then takes each
  `Planned` in order. For a `Move`, it runs each move with `/bin/sh -c`
  in the checkout, its output passed through, reads the checkout again,
  and checks the dependency's pin is the release or newer by
  `rules().order`. Where a move exits other than 0, no tracked file
  changed, or the pin is older, it restores the tracked files with `git
  checkout HEAD -- .` and records the dependency as not moved. Otherwise
  it stages with `git add --update` and commits.
- The tests of `run` are seam tests: a scratch git repository whose watch
  list pins a dependency, and a `Plan` built by hand whose move rewrites
  the watch list's pin with `sed`, so they reach no network. The watch
  list spells no move of its own, which is why the plan is built by hand.

### D4. One commit per dependency, of tracked files alone

Each dependency that reaches its release is one commit, its subject
`chore(deps): bump <name> from <pin> to <version>`, its body each move
it ran, one to a line. A move of a dependency never commits another's
change, and the agent stage reads the branch one dependency at a time.
The subject is a Conventional Commit whose scope `deps` passes the
family's commit-msg hook. `git add --update` stages the tracked files
alone, so an untracked file a package manager writes, such as an
installed module, stays out. A commit the repository's hook refuses
leaves the dependency not moved, and the agent stage takes it.

- Not taken: one commit for the whole item. A failed move halfway would
  leave a commit that holds some dependencies and not others, with no
  line between them.
- Not taken: `git add --all`. It commits what a package manager installs
  where the repository does not ignore it.

### D5. The exit carries the bump's end, and the output its detail

| exit | the bump |
|---|---|
| 0 | moved at least one dependency, none failed, and each moved one's `host-steps` is `none` |
| 1 | left at least one dependency not moved, after moving the rest it could |
| 2 | refused its parameters or the checkout, and ran nothing |
| 3 | moved or met every dependency, and a moved one's `host-steps` is not `none` |
| 4 | moved nothing, every dependency met |

Flume passes the stage only on exit 0 with a commit, so every other end
reaches the agent stage. Exit 4 exists because an exit 0 with no commit
fails in Flume with words that say nothing of why. The output says each
dependency's end, one line each, then each step, then a count:

```
moved pkg:npm/react from 18.3.1 to 19.0.0: npm install react@19.0.0
met pkg:github/boomdrivedev/flume: the checkout pins 0.31.0
not moved pkg:npm/left-pad 1.3.0: declared nowhere in the checkout
moved pkg:github/boomdrivedev/sluice from 0.97.2 to 0.98.0: mise use github:boomdrivedev/sluice@0.98.0
step by hand for pkg:github/boomdrivedev/sluice 0.98.0: Move queue.toml to sluice.toml on each host.
notes unread for pkg:npm/react 19.0.0: a release since the pin may name a step by hand
headwater bump: 2 moved, 1 met, 1 not moved, 2 with a step by hand
```

The carry prompt says what each exit means. Flume keeps the output whole
in the place's `ran/<identity>/output.log`, whose path the failure's
words give.

### D6. The kind: a move, then an agent only where one is needed

```mermaid
stateDiagram-v2
  [*] --> move
  move --> landing: passed
  move --> carry: failed
  carry --> landing: passed
  landing --> fix: place.submission failed
  fix --> landing: passed
  landing --> [*]
```

`plugins/boomdrive/kinds/bump@1/kind.toml`:

```toml
[kinds.bump]
title = "A dependency's bump"
version = 1
lands = true

[kinds.bump.regions.main]
initial = "move"

[kinds.bump.regions.main.states.move]
machine = "command"
params = { command = ["headwater", "bump", "{{params}}"], max_send_backs = 1 }
transitions = [
  { when = { final = "passed" }, to = "landing" },
  { when = { final = "failed" }, to = "carry" },
]

[kinds.bump.regions.main.states.carry]
machine = "stage"
params = { agents = [{}], deliverables = ["report:{{state}}/carry.md"], prompt = "prompts/carry.md" }
transitions = [{ when = { final = "passed" }, to = "landing" }]

[kinds.bump.regions.main.states.fix]
machine = "stage"
params = { agents = [{}], deliverables = ["commits"], prompt = "prompts/fix.md" }
transitions = [{ when = { final = "passed" }, to = "landing" }]

[kinds.bump.regions.main.states.landing]
final = true
transitions = [{ when = { ev = "place.submission", is = "failed" }, to = "fix" }]
```

- `carry` delivers a report, `report:{{state}}/carry.md` in the place's
  own folder, because a step met by what the place takes needs no
  commit, and a stage's deliverable must be made since it started. The
  report says, for each step and each dependency not moved, how it
  stands: met and by what, carried and by which commit, or moved by hand.
- `fix` delivers a commit, since a failed gate needs a change.
- The kind's branch is its name, so places' branches are
  `bump/<place name>`, whose ends millpond matches to read a landing.
- The prompts `prompts/carry.md` and `prompts/fix.md` lie in the
  package. Each says the stage, the place and its branch with Flume's
  parts, gives `{{brief}}` and `{{words}}`, and names one way to ask:
  `flume needs --to ops "<words>"`, ending the stage short. The carry
  prompt says what each exit of D5 means, and that nothing lands before
  each step is met, carried, or put to the drive's ops
  (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
  An exit 4 is put to the drive's ops, since a place with nothing to move
  has nothing to land.
- Not taken: one agent stage for both a failed bump and a failed
  submission. A report would let a failed gate pass with no change, and
  a commit would make a step met by what the place takes write one for
  nothing.

### D7. The default rules are a policy with one word to replace

`plugins/boomdrive/rules.toml` is a settings document of four
`[[rules]]`, in order:

```toml
[[rules]]
name = "release-advisory-bump"
when = { all = [
  { fact = "source", is = "release" },
  { fact = "advisories", exists = true },
  { not = { fact = "advisories", in = ["none", "unread"] } },
  { fact = "level", in = ["patch", "minor"] },
] }
kind = "headwater/bump"
repository = "<repository>"
priority = "high"

[[rules]]
name = "release-advisory"
when = { all = [
  { fact = "source", is = "release" },
  { fact = "advisories", exists = true },
  { not = { fact = "advisories", in = ["none", "unread"] } },
] }
person = "a release that an advisory names, past a minor"
priority = "high"

[[rules]]
name = "release-bump"
when = { all = [
  { fact = "source", is = "release" },
  { fact = "level", in = ["patch", "minor"] },
] }
kind = "headwater/bump"
repository = "<repository>"
priority = "low"
window = "0 6 * * *"

[[rules]]
name = "release-to-a-person"
when = { fact = "source", is = "release" }
person = "a major, a prerelease or an undecided release"
priority = "normal"
```

- An advisory first: the first two rules come before the rest, at
  `high`, with no window, so a release an advisory names is sent at the
  next tick. `unread` advisories name none, so such a release takes the
  ordinary path.
- `source = "release"` keeps a drive's other adapters' captures out.
- The kind is named with no version, so a launch takes the newest
  version the source holds that a lock records.
- `<repository>` is text weir reads as a repository, so the file reads
  as a policy as it stands, and a drive's policy takes each launching
  rule with its own repository in place of it. A comment at the file's
  top says so, and that a drive sends a major to an agent's kind by
  changing `release-to-a-person`'s `person` to a `kind` and a
  `repository`.
- Not taken: `headwater rules --repository <dir>`, printing the rules
  with the repository filled in. millpond reads its policy from the
  inbox's own settings, so a printer's output is the same file with one
  word changed, and a command more.

### D8. The package and the rules are read as Flume and millpond read them

`weir-kinds` and `weir-policy`, at the revision `Cargo.toml` pins for
weir's crates, are dev-dependencies of the plugin. That revision is
weir's `c499c74a`, the first whose `read_package_dir` reads a package
whose one kind is a statechart kind, as `headwater/bump@1` is, and which
Flume's own revision of weir holds. From `4b7bdae`, the revision before
it, it changes weir-kinds and weir-signals alone, so the adapter's
crates read as they did. A test reads the
package with `weir_kinds::read_package_dir` as `headwater/bump@1`, and
the statechart's states, their machines and params and their
transitions. A test reads `rules.toml` with `weir_policy::Policy::read`,
and finds the first rule whose `when.holds` for each capture's facts. The
rules' test runs over every level and every advisories form, five by
three, as one test (`a-rule-over-every-input-is-one-property-test`). No
test reads a prompt for its words (`no-task-reads-markdown`).

- Not taken: `weir-kinds` at a revision of its own, beside the others at
  `4b7bdae`. The family's crates stand at one revision of weir's main, and
  two would build two of each crate they share.

## Risks / Trade-offs

- [A move is shell text run on the host] → headwater spells it from the
  place's checkout, and the version in it holds only characters a shell
  reads as text (D2).
- [The kind finds `headwater` by name, so a host whose headwater is not
  the plugin's release runs another bump] → the set gives both of one
  release, and its check names a plugin beside another headwater; a host
  that sets its own is the host's choice.
- [Until captures carry `host-steps`, every bump reaches an agent] →
  accepted: the bump reads an absent fact as notes unread, so no update
  lands with no agent before headwater names the steps.
- [`cargo update -p` or `uv lock --upgrade-package` can move past the
  release] → the check takes the release or newer.
- [A package manager needs the network or a sign-in] → the bump runs in
  the host user's login environment; a move that fails reaches `carry`.
- [A repository's commit-msg hook refuses `chore(deps)`] → the commit
  fails, the dependency is not moved, and `carry` commits it in the
  repository's form.
- [Two places of one dependency open at once] → each bump moves only
  past the pin the checkout holds, and a release already pinned is met;
  millpond's drop of the earlier place waits on millpond (proposal).

## Migration Plan

Nothing migrates. The plugin gains the package and the rules; the next
release of headwater carries them, and Boomdrive's set pins it. A
repository runs the kind once its lock records `headwater/bump@1`, and a
drive's policy takes the rules. Rollback is a release without them.
