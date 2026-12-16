# Spec Delta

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
- **THEN** it builds the flake on each platform, runs the fast checks of the crates, the plugin and the site on each platform, and checks the Conventional Commits since the newest `v*` tag, and makes no commit, no tag and no GitHub release

#### Scenario: The notes' template

- **WHEN** git-cliff reads `cliff.toml`
- **THEN** its `[changelog]` names no `output`, and `devenv shell -- release-preview` prints the next version and its notes and writes no file
