## ADDED Requirements

### Requirement: The commit hook and the shell take one asserted convco

`devenv.nix` SHALL name the version of convco, SHALL assert it on
nixpkgs' package, and SHALL give that package to the commit-msg hook and
to the shell's `PATH` (`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: The shell's convco

- **WHEN** the devenv shell is entered
- **THEN** `convco --version` prints 0.6.3, and the commit-msg hook runs the same convco

### Requirement: root:commits checks each commit with the commit hook's convco

The task `root:commits` SHALL run the shell's convco with the hook's
flags, `--config .versionrc` and no other, over the commits since the
newest tag `v<major>.<minor>.<patch>` by version, or over every commit
where there is none, merge commits left out. It SHALL be tagged
`check-static`, so each branch's gate runs it, and SHALL never replay a
cached run.

#### Scenario: The tree as it lands

- **WHEN** `root:commits` runs over the tree
- **THEN** convco 0.6.3 finds every commit since the newest release tag conventional by `.versionrc`, and the task passes

#### Scenario: A commit that is not conventional since the newest tag

- **WHEN** a commit since the newest release tag is not a Conventional Commit by `.versionrc`
- **THEN** `root:commits` fails and names the commit

#### Scenario: A commit that is not conventional before the newest tag

- **WHEN** a commit that the newest release tag reaches is not a Conventional Commit
- **THEN** `root:commits` passes

#### Scenario: No release tag

- **WHEN** the history holds no tag `v<major>.<minor>.<patch>`
- **THEN** `root:commits` checks every commit

#### Scenario: The hook and the task agree

- **WHEN** the commit-msg hook refuses a message
- **THEN** `root:commits` fails a commit with that message, since both run the same convco with `--config .versionrc`

## MODIFIED Requirements

### Requirement: The tree makes no version, no tag and no release

No script or workflow of headwater's tree SHALL write a version into a
file, commit one, make a tag or make a GitHub release by a step of its
own. git-cliff, in timber's publish, names each version under
`cliff.toml`, and timber, which the workflow `publish` runs by timber's
action, tags the commit that main landed. `cliff.toml` SHALL name no
output for git-cliff to write, so headwater takes no release commit.

#### Scenario: A push to main

- **WHEN** `.github/workflows/ci.yml` runs on a push to main
- **THEN** it builds the flake on each platform, runs the fast checks of the crates, the plugin and the site on each platform, and makes no commit, no tag and no GitHub release

#### Scenario: The notes' template

- **WHEN** git-cliff reads `cliff.toml`
- **THEN** its `[changelog]` names no `output`, and `devenv shell -- release-preview` prints the next version and its notes and writes no file
