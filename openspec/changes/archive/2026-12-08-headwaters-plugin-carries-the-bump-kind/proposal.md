## Why

headwater's Boomdrive plugin is one package for the whole update path:
millpond's adapter, the kind `headwater/bump` with one script that runs
any ecosystem's move, and the default rules
(`headwaters-plugin-carries-the-whole-update-path-as-one-package`).
Today the plugin holds the adapter alone. A capture names a release, its
level, its advisories and its move, but no kind runs that move, and no
rule sends a release anywhere. Each operator would write the same kind,
the same script and the same rules again, and an update could land with
no agent past a release whose notes ask a host for a step by hand
(`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
Boomdrive's set waits on this: it pins headwater's first release whose
plugin holds the kind `bump`.

## What Changes

- **The bump, `headwater bump <params>`.** One command runs the move to
  each release that a launch's parameters name, in any ecosystem that
  headwater reads. It reads the parameters millpond gives a launch, the
  facts of each release in the item. For each dependency, it takes the
  newest release that the item names, spells that release's move itself
  from the place's checkout as the capture spelled it, and runs it. It
  runs no text from the parameters. It checks that the move reached the
  release, and commits each dependency's move as one commit. Its exit
  says how the run ended: moved with no step by hand, moved with a step
  by hand to weigh, nothing left to move, a dependency not moved, or
  parameters refused. Its logic is the plugin's, as the capture's is,
  and the command line carries it as it carries `headwater capture`.
  headwater's core still never changes a repository.
- **The kind `headwater/bump`.** The plugin holds the package
  `plugins/boomdrive/kinds/bump@1/`, one statechart kind that lands. Its
  first stage is a command stage that runs `headwater bump {{params}}`.
  The place lands with no agent only where that stage passes: every
  dependency moved, and no release from its pin up to the new one names
  a step that a host takes by hand. Any other end of the bump goes to the
  kind's agent stage, `carry`, which finds each step met, carries it in
  the change, or stops short to the drive's ops. A failed submission goes
  to the agent stage `fix`.
- **The default rules.** The plugin holds `plugins/boomdrive/rules.toml`,
  four rules in weir's policy format that a drive's policy takes, each
  with the drive's own repository. A release that an advisory names
  comes first, at a high priority: a patch or a minor goes to
  `headwater/bump` at once, and any other level to a person. Then a
  patch or a minor goes to `headwater/bump`, gathered once a day, and a
  major, a prerelease or an undecided release goes to a person. A drive's
  policy sends a major to an agent's kind in place of a person.
- **Its record.** A proposed MADR record in `docs/adr/` gives the choice
  that the bump spells and runs its own move, and runs no text that the
  parameters carry.
- **Its words.** The site's how-it-fits page and the README say what the
  plugin carries now, with an example of the kind and of a rule.

Out of scope, each waiting on a later change or on none:

- The path in a repository's CI, as a scheduled job that takes the
  captures, the rules and the bump in one job, as Dependabot does
  (`headwaters-plugin-carries-the-whole-update-path-as-one-package`). It
  waits on a later change of headwater's, which no plan holds yet.
- A later release's update ending an earlier update of the same
  dependency that has not landed. millpond is the caller of both places
  and holds both items' facts, so millpond drops the earlier place
  through `flume drop`. It waits on a change of millpond's. headwater's
  part holds already: each capture reads the notes from the pin, so a
  later capture names each step that an earlier one names. The bump's
  part is in this change: a bump whose release the checkout already
  pins moves nothing and says so.
- The capture's fact `host-steps`, which this change reads. It is the
  change `headwater-names-each-step-by-hand-since-the-pin`. Until it
  lands, no capture carries the fact, and the bump treats its absence as
  notes it could not read, so no update lands with no agent.
- The move of a flake input pinned at a tag. It is the change
  `headwater-spells-the-move-for-a-flake-input-pinned-at-a-tag`, on the
  bolt `bolt/headwater-moves-a-flake-input-to-a-new-tag`. The bump
  runs whatever move headwater spells, and a declaration that spells
  none goes to the agent stage.
- millpond taking the plugin's rules by reference. A drive's policy
  copies them, and no change is planned for it.
- Locking the kind. A repository's chore or a person locks
  `headwater/bump@1` (`the-set-gives-headwaters-plugin-to-millpond-and-flume-and-locks-no-kind`).

## Capabilities

### New Capabilities

- `release-bumps`: `headwater bump`, the kind's one script: the
  parameters it reads, the move it spells and runs for each dependency,
  its check that the move reached the release, its commits, the steps by
  hand it names, and its exit.
- `bump-kind`: the package `headwater/bump@1`: its stages, its command,
  where each end of the bump goes, and its prompts.
- `default-rules`: the plugin's default rules: the release each rule
  matches, the kind or person it sends it to, its priority and its
  window.

### Modified Capabilities

None.

## Impact

- `plugins/boomdrive`: a module `bump.rs` with the bump's logic, the
  package `kinds/bump@1/` with `kind.toml` and its two prompts, and
  `rules.toml`.
- `crates/headwater`: the subcommand `bump`, which calls the plugin.
- `Cargo.toml`, `plugins/boomdrive/Cargo.toml` and `Cargo.lock`:
  `weir-kinds` and `weir-policy` at the revision the workspace pins for
  weir's crates, as dev-dependencies, so a test reads the package and the
  rules as Flume and millpond read them; that revision moves to weir's
  `c499c74a`, the first that reads a statechart kind's package.
- `docs/adr/`: one proposed record.
- The site's how-it-fits page and the README.
- No lookup is asked anything new. The bump reads the checkout alone.
- Boomdrive's set pins the first headwater release that holds the kind
  (the change `the-set-carries-headwater-and-names-its-adapter-for-millpond`
  in boomdrive).
