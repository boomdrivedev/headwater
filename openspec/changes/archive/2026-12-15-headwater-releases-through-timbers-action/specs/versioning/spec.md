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
- **THEN** it builds the flake on each platform, runs the fast layer and checks the Conventional Commits since the newest `v*` tag, and makes no commit, no tag and no GitHub release

#### Scenario: The notes' template

- **WHEN** git-cliff reads `cliff.toml`
- **THEN** its `[changelog]` names no `output`, and `devenv shell -- release-preview` prints the next version and its notes and writes no file

## ADDED Requirements

### Requirement: The workflow publish publishes each landing by timber's action

`.github/workflows/publish.yml` SHALL run, on each push to `main`, one
job whose one step is `boomdrivedev/timber-action@v1`, given the
registry and the drive by the variables `TIMBER_REGISTRY` and
`TIMBER_DRIVE`, and granted `contents: write`, `id-token: write` and
`packages: write`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`).

#### Scenario: A push to main publishes and follows

- **WHEN** `.github/workflows/publish.yml` runs on a push to main
- **THEN** its one job runs `boomdrivedev/timber-action@v1` with the registry and the drive, which publishes the pushed head and follows each version that the publish named, signing as `main`

### Requirement: The publish job holds no step of timber's beside the action

The job `publish` SHALL hold no step but the action's: none installs
timber, writes timber's settings, or runs `timber publish` or
`timber follow`. It SHALL run in the concurrency group `timber-publish`,
cancelling none in progress
(`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`).

#### Scenario: The job as it lands

- **WHEN** `.github/workflows/publish.yml` is read
- **THEN** its job `publish` has one step, `uses: boomdrivedev/timber-action@v1`, and the concurrency group `timber-publish` with `cancel-in-progress: false`

### Requirement: timber's policy names main's workflow as its signer

`.config/timber.toml`'s `[signers.main]` SHALL list
`https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/main`
with `kinds = ["provenance", "promotion"]`, the workflow it lists SHALL
be in the tree, and `[acceptance]` SHALL require a provenance that
`main` signed. `root:release` SHALL fail naming the file and each break
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `root:release` reads the tree's `.config/timber.toml` and finds `.github/workflows/publish.yml`
- **THEN** it passes

#### Scenario: A signer that is not main's workflow

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[signers.main]`, one whose `main` lists `ci.yml`, one whose `main` lists `refs/heads/beta`, one whose `main` has `kinds = ["provenance"]`, and a tree with no `.github/workflows/publish.yml`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and the break

#### Scenario: An acceptance that does not require main's provenance

- **WHEN** `root:release-cases` gives, each in a copy of the tree, a policy with no `[acceptance]`, and one whose `[acceptance]` requires a provenance by `laptop`
- **THEN** `root:release` fails over each copy, naming `.config/timber.toml` and `[acceptance]`
