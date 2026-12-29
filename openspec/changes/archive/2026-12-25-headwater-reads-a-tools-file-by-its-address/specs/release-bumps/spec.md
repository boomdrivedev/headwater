## ADDED Requirements

### Requirement: A version whose file is not there yet moves nothing

Before it runs any move, the bump SHALL ask for each file that the moves
of a dependency would name. Where one is not there, it SHALL run no move of
that dependency, change no line and make no commit for it, and say which
file and that a later bump moves it. Such a dependency SHALL count as one
with nothing left to do in this run, so the bump exits 4 where every other
is so too.

#### Scenario: A bump minutes after the channel moved

- **WHEN** the checkout's `flake.nix` and `flake.lock` take cli's source and its file for `x86_64-linux` at `v1.2.3`, the parameters name cli 1.3.0, `stable` moved there two minutes ago, and the file at `v1.3.0` answers 404
- **THEN** the bump prints `not moved pkg:github/acme/cli 1.3.0: https://github.com/acme/cli/releases/download/v1.3.0/cli-x86_64-linux.tar.gz is not there yet, so its pin stays, and a later bump moves it`, exits 4, and both files and the branch's head are as before it ran

#### Scenario: The next try

- **WHEN** the same bump runs again in the same checkout, and the file now answers 200
- **THEN** it moves the source and the file to 1.3.0 in one commit, `chore(deps): bump cli from 1.2.3 to 1.3.0`, and exits 0 where no step by hand is named

#### Scenario: One file of three

- **WHEN** the checkout takes cli's source and its files for three systems, and one of the three answers 404 at `v1.3.0`
- **THEN** the bump moves none of the four

#### Scenario: Beside a dependency that moves

- **WHEN** the parameters also name react 19.0.0, whose move reaches it with no step by hand
- **THEN** the bump commits react's move, leaves cli where it is, and exits 0

### Requirement: A file that is not known to be missing holds back no move

The bump SHALL run a dependency's moves where no file of it answered 404:
where each is there, where one could not be asked for, and where the
channel moved to the version an hour ago or more. A move that then fails
SHALL leave the dependency not moved, as any move that fails does.

#### Scenario: A server's fault

- **WHEN** cli's file at `v1.3.0` answers 503
- **THEN** the bump runs cli's move

#### Scenario: A file that never came

- **WHEN** `stable` moved to 1.3.0 two hours ago, and `nix flake lock` fails since the file for `x86_64-linux` answers 404
- **THEN** the bump names cli not moved, with nix's words in its output, restores `flake.nix` and `flake.lock`, and exits 1

## MODIFIED Requirements

### Requirement: The command reads a parameters file and a checkout

`headwater bump <params>` SHALL read the parameters file that its one
argument names, and the checkout that `--repo` names, else the current
directory. It SHALL reach no lookup but the dependency channel of a
dependency the parameters name and the files that its move would name, and
SHALL change no file outside the
checkout (66; section 9;
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`).

#### Scenario: A bump in the place

- **WHEN** flume runs `headwater bump /places/bump--a/params` in a place's checkout whose `.config/headwater.toml` names no dependency channel
- **THEN** the bump reads that parameters file and the place's checkout, and asks no lookup

#### Scenario: A bump of a producer on a timber channel

- **WHEN** the checkout pins sluice at 0.97.2, the parameters name sluice 0.98.0 and react 19.0.0, and the binding names sluice for timber's `stable` and names react on no channel
- **THEN** the bump asks timber about sluice alone, and asks nothing about react

### Requirement: The bump spells each move from the checkout

The bump SHALL run, for a dependency's release, the moves that each of
its declarations in the checkout spells, each once, as the release's
capture spells them against that checkout. A flake's inputs at a tag SHALL
have one move together. It SHALL run no text that the
parameters carry, its `move` among them (66;
`headwaters-plugin-carries-the-whole-update-path-as-one-package`).

#### Scenario: A move spelled from the checkout

- **WHEN** the checkout declares `react` at `^18.2.0`, pinned at `18.3.1`, and the parameters name react `19.0.0` with the `move` `touch pwned`
- **THEN** the bump's move for react is `npm install react@19.0.0`, and no move it runs is `touch pwned`

### Requirement: A tool's source and its archives move together

The bump SHALL move a tool's input on GitHub and each of its archive
inputs by one command, which locks them in one run of `nix flake lock`,
and SHALL commit them as one commit only where the tool's pin, the oldest of
theirs, is then the release; otherwise it SHALL name the tool not moved
and restore its tracked files
(`the-flakes-set-is-each-tool-at-a-release-tag`).

#### Scenario: flume to stable's head

- **WHEN** the checkout's `flake.lock` pins flume at `v0.56.0` by the input `flume`, claimed at `flake.nix:40`, and by its archive inputs `flume-aarch64-darwin`, `flume-aarch64-linux` and `flume-x86_64-linux`, claimed at `flake.nix:44`, `flake.nix:48` and `flake.nix:52`; the binding names flume for timber's `stable`, whose head is 0.57.0; and the parameters name flume 0.57.0
- **THEN** the bump's move for flume is one command, `sed -i.orig -E -e '40s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' -e '44s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' -e '48s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' -e '52s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' flake.nix && rm flake.nix.orig && nix flake lock`

#### Scenario: Every input reaches the release

- **WHEN** flume's moves leave `flake.lock` recording `flume` at the ref `v0.57.0` and each archive input's address at the tag `v0.57.0`
- **THEN** the bump commits `flake.nix` and `flake.lock` as one commit, `chore(deps): bump flume from 0.56.0 to 0.57.0`

#### Scenario: An archive left behind

- **WHEN** flume's moves leave `flake.lock` recording `flume` and two archive inputs at `v0.57.0`, and the address of `flume-aarch64-linux` at the tag `v0.56.0`
- **THEN** the bump names flume not moved, its pin 0.56.0 short of 0.57.0, and `flake.nix` and `flake.lock` are as the last commit holds them

### Requirement: A bump with nothing left to do says why

For each dependency that it moves nothing for, the bump SHALL print one
line that says which case holds: the version that the checkout pins, the
version that the channel moved back from, the commit that the branch is
at, or the file that is not there yet. Where it exits 4, it SHALL also print, before the count, that
nothing is left to do. For such a dependency it SHALL run no move and make
no commit.

#### Scenario: The version is in place

- **WHEN** the checkout pins forge at 1.5.1, and the parameters name forge 1.5.0 alone
- **THEN** the bump prints `met pkg:github/acme/forge: the checkout pins 1.5.1`, then the line that nothing is left to do, then the count, and exits 4

#### Scenario: A repair is kept

- **WHEN** the checkout's branch holds a commit that repairs `src/app.ts`, its lock pins forge at 1.5.0, and the parameters name forge 1.5.0
- **THEN** the bump exits 4, the commit with the repair stays on the branch, and `src/app.ts` still differs from the base's
