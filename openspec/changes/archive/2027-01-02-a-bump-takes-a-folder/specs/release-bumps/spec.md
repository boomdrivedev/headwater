# Spec Delta

## MODIFIED Requirements

### Requirement: The parameters are one fact object per release

The parameters SHALL be a JSON list of at least one object, one for each
release of the item, each holding `identity`, a Package URL headwater
reads, and `version`, text of ASCII letters, digits, `.`, `+`, `-`, `_`
and `~` alone. `host-steps` SHALL be `none`, `unread`, a list of texts,
or one text other than those two, which is one step, as weir spells a
fact of one value as the value; it SHALL be read as `unread` where
absent. Every other fact but `folder` SHALL be read as nothing.

#### Scenario: Two releases and the facts the bump reads

- **WHEN** the parameters are `[{"identity": "pkg:npm/react", "version": "19.0.0", "level": "major", "host-steps": "none"}, {"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0"}]`
- **THEN** the bump reads react at 19.0.0 with no step by hand, and sluice at 0.98.0 with its notes unread

#### Scenario: One step, spelled as the value

- **WHEN** the parameters are `[{"identity": "pkg:github/boomdrivedev/sluice", "version": "0.98.0", "host-steps": "Move queue.toml to sluice.toml on each host."}]`
- **THEN** the bump reads sluice at 0.98.0 with that one step by hand

## ADDED Requirements

### Requirement: The parameters can name one folder

A release in the parameters MAY hold `folder`, the path of a folder inside the
checkout: names with `/` between them, none of them empty, `.` or `..`, and no
control character. Each release SHALL name the same folder, or none SHALL name
one. The bump SHALL refuse any other `folder` as it refuses each parameter out
of its form.

#### Scenario: A folder named

- **WHEN** the parameters are `[{"identity": "pkg:github/acme/forge", "version": "1.5.0", "folder": "playgrounds/next"}]`
- **THEN** the bump reads forge at 1.5.0, for the folder `playgrounds/next`

#### Scenario: Each kind of refusal of a folder

- **WHEN** the one release's `folder` is, in turn, `3`, `../next`, `/playgrounds/next`, an empty text and a text with a line break
- **THEN** each run exits 2, names `params[0].folder` and why, asks no channel and commits nothing

#### Scenario: Two folders in one launch

- **WHEN** the first release names the folder `playgrounds/next`, and the second names `playgrounds/beta`, or none
- **THEN** the bump exits 2, names `params[1].folder`, says that a bump is for one folder, and commits nothing

### Requirement: A folder that the checkout does not track is refused

Where git tracks no file under the folder that the parameters name, the bump
SHALL exit 2, naming the folder, ask no channel and run no move. It SHALL look
after it has taken in a revision that its change conflicts with. A link to a
folder SHALL be no folder.

#### Scenario: A misspelt folder

- **WHEN** the parameters name the folder `playgrounds/nxt`, which the checkout does not hold
- **THEN** the bump prints `refused params[0].folder: "playgrounds/nxt" is no folder of the checkout that holds a file git tracks`, exits 2, and the branch's head is as before it ran

#### Scenario: A link to a folder

- **WHEN** the parameters name `current`, a link that git tracks to `playgrounds/next`
- **THEN** the bump exits 2, naming `current`

### Requirement: A bump for a folder goes by the folder alone

Where the parameters name a folder, the bump SHALL read the pins, the
declarations and `.config/headwater.toml` of that folder as it reads those of
a checkout, and run each move in it. It SHALL read no declaration and no
settings outside the folder. It SHALL take in a conflicting revision for the
whole checkout
(`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: One playground of two

- **WHEN** `playgrounds/next` and `playgrounds/beta` each pin forge at 1.4.0, the settings of `playgrounds/next` name forge for timber's `stable`, which holds 1.5.0, and the parameters name forge 1.5.0 for the folder `playgrounds/next`
- **THEN** the bump moves forge to 1.5.0 in `playgrounds/next`, each file of `playgrounds/beta` is as before it ran, and it exits 0 where no step by hand is named

#### Scenario: Settings at the root

- **WHEN** the root's `.config/headwater.toml` names forge for `stable`, and the folder that the parameters name holds no such file
- **THEN** the bump takes forge as a dependency on no channel

#### Scenario: Made again after a conflict

- **WHEN** a bump moved forge in `playgrounds/next`, the base changed the same lines of `playgrounds/next/flake.lock` and took forge 1.5.0 in `playgrounds/beta`, and the bump runs again with the base's revision
- **THEN** it takes in the base's copy of each file that it moved in `playgrounds/next`, moves forge there again, and `playgrounds/beta` is as the base holds it

### Requirement: A bump in a folder changes no tracked file outside it

Where the checkout that the bump moves is a folder of a repository, named by
the parameters or by `--repo`, and the moves of a dependency change a tracked
file outside it, the bump SHALL name that dependency not moved, with each such
file. Whatever keeps a dependency from its move, the bump SHALL restore each
tracked file that its moves changed, in the folder and outside it.

#### Scenario: A move that reaches outside

- **WHEN** the moves of acme-cli in `playgrounds/next` bring its pin to its release and also change `versions.txt` at the repository's root
- **THEN** the bump names acme-cli not moved, with `versions.txt`, commits nothing for it, and both files are as the last commit holds them

#### Scenario: A move that fails after a change outside

- **WHEN** the moves of acme-cli in `playgrounds/next` change `versions.txt` at the repository's root and exit 1, and zod's move after it reaches its release
- **THEN** `versions.txt` is as the last commit holds it, and zod's commit holds zod's change alone

### Requirement: The bump says which folder it moved

Where the parameters name a folder that the bump goes by, the bump SHALL print
the line `folder <path>` before it reads any pin. The body of each move's
commit in a folder of a repository SHALL begin with the line `In the folder
<path>:`, the path from the repository's root, and then give the moves. The
commit's subject SHALL be the one that any move has.

#### Scenario: The output and the commit

- **WHEN** the bump moves forge from 1.4.0 to 1.5.0 by `mise use github:acme/forge@1.5.0` in the folder `playgrounds/next`
- **THEN** its output holds the line `folder playgrounds/next`, and its commit is `chore(deps): bump forge from 1.4.0 to 1.5.0`, whose body is `In the folder playgrounds/next:`, an empty line and `mise use github:acme/forge@1.5.0`

#### Scenario: A bump for the whole repository

- **WHEN** the parameters name no folder, and the bump runs at the repository's root
- **THEN** its output holds no line `folder`, and its commit's body is the moves alone
