# Spec Delta

## ADDED Requirements

### Requirement: A bump with a binding it cannot read is refused

Where `.config/headwater.toml` is refused, or is no text, the bump SHALL
be refused: it SHALL exit 2 with the file, the table and the key in its
words, as `headwater check` gives them, move nothing, commit no move and
ask no channel. It SHALL read the file after it has taken in a revision
that its change conflicts with.

#### Scenario: A cadence under the least

- **WHEN** `.config/headwater.toml` holds a `[[timber]]` entry for forge and, under `[tiers.favorites]`, `cadence = "30m"`, and the parameters name forge 1.5.0
- **THEN** the bump prints `` refused .config/headwater.toml: [tiers.favorites] cadence: `30m` is under the least time, `1h`: write `1h` or more ``, exits 2, asks timber nothing and changes nothing

#### Scenario: No binding

- **WHEN** the checkout holds no `.config/headwater.toml`
- **THEN** the bump goes on, with no dependency on a channel

### Requirement: A bump whose dependency may have an unread declaration is refused

The bump SHALL be refused in the same way where a declaration that could
not be read may be one of a dependency that the parameters name: a whole
file that can declare its Package URL type; a declaration whose address
names its repository; or an entry of its name whose address names none.
The words SHALL give the declaration's place, the dependency and the
reason. Any other unread declaration SHALL stop no bump.

#### Scenario: A file that does not parse

- **WHEN** the watch list pins forge at 1.4.0, `mise.toml` does not parse, and the parameters name forge 1.5.0
- **THEN** the bump exits 2, says that `mise.toml` may declare `pkg:github/acme/forge` and why it is unread, and moves nothing

#### Scenario: An entry of the same name

- **WHEN** one `package.json` declares `react` at `^18.2.0`, another declares it at `catalog:`, and the parameters name react 19.0.0
- **THEN** the bump exits 2, naming the second declaration

#### Scenario: A file of another ecosystem

- **WHEN** a `go.mod` does not parse, and the parameters name react 19.0.0
- **THEN** the bump moves react

#### Scenario: A line that says nothing of what it declares

- **WHEN** a `Dockerfile` holds `FROM $BASE`, and the parameters name react 19.0.0
- **THEN** the bump moves react

#### Scenario: A move that leaves a file unread

- **WHEN** the moves of acme-cli bring its pin in the watch list to 1.3.0, and leave a `mise.toml` that does not parse
- **THEN** the bump names acme-cli not moved, with that file, and the tracked files are as the last commit holds them
