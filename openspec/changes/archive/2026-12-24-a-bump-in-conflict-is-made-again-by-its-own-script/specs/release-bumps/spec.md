# Spec Delta

## ADDED Requirements

### Requirement: The bump takes in the revision that its change conflicts with

Where `FLUME_CONFLICT_REVISION` names a revision, the bump SHALL merge it
into the checkout's branch, and commit the merge, before it reads the
checkout or asks a channel. It SHALL merge nothing where the branch holds
the revision already, or where the variable is absent. It SHALL refuse a
value that is no full commit id, and a checkout in which a merge is under
way, exiting 2
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: Two tools in one lock file

- **WHEN** a bump moved forge from 1.4.0 to 1.5.0 in `flake.nix` and `flake.lock`, the base took anvil 2.1.0 in the same two files, git merges `flake.nix` cleanly and finds `flake.lock` in conflict, and the bump runs with the base's revision
- **THEN** it commits a merge whose parents are the branch's head and that revision, then forge's move from 1.4.0 to 1.5.0 as one commit, both files pin forge 1.5.0 and anvil 2.1.0, and it exits 0

#### Scenario: A first run

- **WHEN** the bump runs with no `FLUME_CONFLICT_REVISION`
- **THEN** it merges nothing, and its commits, output and exit are those of a bump that knows no such variable

#### Scenario: A revision taken in already

- **WHEN** the bump runs a second time with the same revision
- **THEN** it makes no second merge, and goes on from the branch's head

#### Scenario: A value of another form

- **WHEN** `FLUME_CONFLICT_REVISION` is `--abort`, empty, or `main`
- **THEN** the bump exits 2, naming the variable, and changes nothing

#### Scenario: A merge under way

- **WHEN** the bump runs with the base's revision in a checkout where someone's merge waits for its commit, with no tracked file changed
- **THEN** the bump exits 2, and that merge is still under way

### Requirement: The merge holds the base's copy of each file that the bump moved

In that merge, the bump SHALL take the base's copy, whole, of each file
that a move's commit on the branch changed, whether or not git finds the
file in conflict. Every other file SHALL be as git merges it. A move's
commit is one since the base's revision that the branch last took in, with
a subject of the form that the bump writes.

#### Scenario: A file that merges cleanly

- **WHEN** the bump moved forge in `flake.nix` and `flake.lock`, and only `flake.lock` is in conflict
- **THEN** the merge's copies of both files are the base's own, so forge's pin and its claim are again at 1.4.0 when the bump plans its move

#### Scenario: A carried step in a file of its own

- **WHEN** an agent's commit on the branch changed `hosts.toml` alone, the base did not, and `flake.lock` is in conflict
- **THEN** the merge holds the agent's `hosts.toml`

### Requirement: A conflict that is not the bump's own is left to an agent

The bump SHALL exit 5 where a file that no move changed is in conflict,
where a file that a move changed now holds another change, where the
revision holds no such file, or where git cannot merge it. It SHALL name
each file and why, plan no move, and leave the branch and the tracked files
as they were. No other end SHALL exit 5.

#### Scenario: Another file in conflict

- **WHEN** an agent's commit on the branch changed `src/app.rs`, and the base changed the same line
- **THEN** the bump names `src/app.rs`, exits 5, and the branch's head, the tracked files and the absence of a merge under way are as before it ran

#### Scenario: A repair in a file that the bump moved

- **WHEN** the bump moved forge in `flake.nix`, an agent then changed another line of `flake.nix`, and `flake.lock` is in conflict
- **THEN** the bump names `flake.nix` as holding a change that no move made, and exits 5

#### Scenario: A file that the base removed

- **WHEN** the bump moved forge in `tools.toml`, and the base removed that file
- **THEN** the bump names `tools.toml`, and exits 5

#### Scenario: A revision that the clone does not hold

- **WHEN** the revision is a full commit id that the checkout's repository does not hold
- **THEN** the bump says so with git's words, and exits 5

### Requirement: A change that no move made is found by each copy that a move began from

The bump SHALL count a file that a move changed as holding another change
where the copy that a move's commit began from is neither one that an
earlier move's commit left nor that of the base's revision last taken in.
It SHALL count it so too where the branch's head holds neither the copy that
the last move's commit left nor that revision's.

#### Scenario: A repair under a later move

- **WHEN** an agent merged the base's revision, kept its own repair of `flake.nix` in that merge, and moved forge again on top of it, and the bump then runs with a later revision of the base
- **THEN** the bump names `flake.nix` as holding a change that no move made, exits 5, and the branch's head and the tracked files are as before it ran

#### Scenario: Made again twice with no repair

- **WHEN** a bump was made again on one revision of the base, no commit but its moves and its merge is on the branch, and it runs with a later revision
- **THEN** it takes that revision in, and does not exit 5

### Requirement: A bump made again moves to the version its launch names

After it took in a revision, the bump SHALL plan and move each dependency
as a first run does, by the parameters of its launch and the pins of the
merged checkout. It SHALL move none past the newest version that they name,
whatever its channel's head is
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: The channel moved on meanwhile

- **WHEN** the launch names forge 1.5.0, the base pins forge at 1.4.0 after the merge, and `stable` holds 1.5.0 and has moved on to 1.6.0
- **THEN** the bump moves forge to 1.5.0

#### Scenario: One of two tools merged first

- **WHEN** the launch names forge 1.5.0 and anvil 2.1.0, another bump moved forge to 1.5.0 and merged first, and the bump, whose branch holds both its moves, runs with the base's revision
- **THEN** forge is met, the bump's one new move is anvil's to 2.1.0, and it exits 0, so the place is submitted

#### Scenario: The older version merged first

- **WHEN** the launch names forge 1.5.0, and the base took forge 1.4.1 from another bump
- **THEN** the bump's second commit on the branch is `chore(deps): bump forge from 1.4.1 to 1.5.0`

### Requirement: A bump made again can find nothing left to do

Where the merged checkout leaves nothing to move, the bump SHALL keep the
merge that it committed, and exit with its code for nothing left to do.
Where the branch held no change but the moves, its files SHALL then be
those of the revision taken in
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: Two quick versions of one tool, the second merged first

- **WHEN** forge 1.4.1 and 1.5.0 each started a bump from 1.4.0, the bump to 1.5.0 merged first, and the bump to 1.4.1 runs again on its branch, which holds its older commit, with the base's revision
- **THEN** it commits the merge, moves nothing, exits with the code for nothing left to do, and `git diff` between that revision and the branch's head is empty

#### Scenario: An agent's repair still in the files

- **WHEN** the same bump's branch also holds an agent's change of `src/app.rs`, which the base did not touch
- **THEN** it exits with the same code, and the branch's head differs from that revision in `src/app.rs` alone

### Requirement: The bump never moves work that is committed

The bump SHALL rebase nothing and rewrite no commit. Each commit that the
branch held before a run SHALL be an ancestor of the branch's head after
it (`flume-never-keeps-a-place-current-with-its-base`).

#### Scenario: Made again twice

- **WHEN** a bump conflicts, is made again, and conflicts again with a later revision of the base
- **THEN** after the third run the branch's head descends from each move's commit, from both merges and from both revisions
