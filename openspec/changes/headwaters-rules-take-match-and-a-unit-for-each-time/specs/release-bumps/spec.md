# Spec Delta

## ADDED Requirements

### Requirement: A bump with a binding it cannot read is refused

Where `.config/headwater.toml` is refused, or cannot be read as text, the
bump SHALL be refused: it SHALL exit 2 with the file in its words, and the
table and the key where they are what is refused, as `headwater check` gives
them, move nothing, commit no move and ask no channel. The bump SHALL read the
file after it has taken in a revision that its change conflicts with.

#### Scenario: A cadence under the least

- **WHEN** `.config/headwater.toml` holds a `[[timber]]` entry for forge and, under `[tiers.favorites]`, `cadence = "30m"`, and the parameters name forge 1.5.0
- **THEN** the bump prints `` refused .config/headwater.toml: [tiers.favorites] cadence: `30m` is under the least time, `1h`: write `1h` or more ``, exits 2, asks timber nothing and changes no file

### Requirement: A binding is missing only where nothing stands at its path

The bump SHALL take `.config/headwater.toml` for missing only where nothing
stands at its path. A link to nothing there, or at `.config`, SHALL be a file
that cannot be read, which refuses the bump.

#### Scenario: A link to nothing

- **WHEN** `.config` is a link to a folder that is not there
- **THEN** the bump exits 2, says that `.config` is a link to nothing, and moves nothing

#### Scenario: No binding

- **WHEN** the checkout holds no `.config/headwater.toml`
- **THEN** the bump goes on, with no dependency on a channel

### Requirement: A dependency with an unread declaration of its own is not moved

Where the reading of the checkout gives a declaration as unread, and it may be
one of a dependency that the parameters name, the bump SHALL name that
dependency not moved, with the declaration's place and the reason in its line,
and exit 1, whatever its other pins say, and SHALL ask no channel about it.
Every other dependency SHALL go on.

#### Scenario: A file that does not parse

- **WHEN** the watch list pins forge at 1.4.0, `mise.toml` does not parse, and the parameters name forge 1.5.0
- **THEN** the bump names forge not moved, says that `mise.toml` may declare it and why it is unread, and exits 1

#### Scenario: One dependency of a bump

- **WHEN** one file declares `react` at 18.2.0, a `package.json` declares it at `catalog:`, and the parameters name react 19.0.0 and forge 1.5.0
- **THEN** the bump moves forge and commits it, names react not moved with the second declaration, and exits 1

### Requirement: An unread declaration is matched to a dependency

An unread declaration may be a dependency's where it is a whole file that can
declare its Package URL type, where its address names its repository, or where
its address names none, or it gives none, and its entry has the dependency's
name. The bump SHALL compare Python's names as Python does, any run of `-`,
`_` and `.` as one.

#### Scenario: A Python name in another spelling

- **WHEN** a `pyproject.toml` holds an unread entry `foo__.Bar`, and the parameters name `pkg:pypi/foo-bar`
- **THEN** the bump names `pkg:pypi/foo-bar` not moved

#### Scenario: A package of another scope

- **WHEN** a `package.json` declares `@acme/react` at `catalog:`, and the parameters name `pkg:npm/react`
- **THEN** that entry does not keep `pkg:npm/react` from its move

### Requirement: A bump names each other unread declaration

The bump SHALL print one line for each other declaration that the reading of
the checkout gives as unread and that can declare the Package URL type of a
dependency that the parameters name, with its place and the reason. Such a
line SHALL change no exit and keep no dependency from its move.

#### Scenario: An entry of another name

- **WHEN** a `package.json` declares `left-pad` at `catalog:`, and the parameters name react 19.0.0, which every declaration of it pins
- **THEN** the bump moves react, prints a line that begins `unread package.json#/dependencies/left-pad (npm): `, and exits as it would without that entry

#### Scenario: A file of another ecosystem

- **WHEN** a `Dockerfile` holds `FROM $BASE`, and the parameters name react 19.0.0
- **THEN** the bump moves react and says nothing of the `Dockerfile`

### Requirement: A move that leaves a file unread is no move

After a dependency's moves, the bump SHALL compare the reading of the checkout
with the one before them. Where the later one gives as unread what the earlier
one read, or the binding cannot be read, the bump SHALL name the dependency
not moved, with the place and the reason, and restore its files. What was
unread before the moves SHALL undo none. The bump SHALL compare a file or an
entry with a name by that name, and a line or a lock's node by the count of its
reason in its file.

#### Scenario: A file that no longer parses

- **WHEN** the moves of acme-cli bring its pin in the watch list to 1.3.0, and leave a `mise.toml` that does not parse
- **THEN** the bump names acme-cli not moved, with that file, and the tracked files are as the last commit holds them

#### Scenario: One entry broken and another mended

- **WHEN** a `package.json` declares `react` at `catalog:` under `dependencies` and at 18.2.0 under `devDependencies`, and the moves of acme-cli, which reach its release, leave the two the other way round
- **THEN** the bump names acme-cli not moved, with `package.json#/devDependencies/react`, and the tracked files are as the last commit holds them

#### Scenario: An entry unread all along

- **WHEN** a `package.json` declares `left-pad` at `catalog:` before and after the moves of acme-cli, which reach its release
- **THEN** the bump commits the move of acme-cli
