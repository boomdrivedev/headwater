---
number: 19
title: headwater publishes each landing by timber's action
status: proposed
date: 2026-12-15
decision-makers:
- the change headwater-releases-through-timbers-action's design
- its code stage, which wrote it into `.github/workflows/publish.yml`, `.config/timber.toml`, `check-release.sh` and `check-release-cases.sh`
---

# headwater publishes each landing by timber's action

Status: proposed, until the user has seen it as a record. The workflow
being timber's action, at `v1`, is the user's and the bolt's; the
signer's kinds, the acceptance and the check are the change's design's
own (D2 to D4), made on the rules written, so cheap to change.

## Context and problem statement

`.config/timber.toml` declares what timber releases of headwater
(record 0018), and nothing ran timber's publish: no workflow of
headwater's published a landing of `main`. Main's job runs
`timber publish` and then `timber follow` by one step of timber's own
GitHub Action, `boomdrivedev/timber-action`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`,
`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`). The user,
on 2026-12-13, of a hand-written publish job: "We built a timber GitHub
action for the whole purpose of not having to … have duplicated actions
like this all over the place and workflows all like this all over the
place." timber-action `v1.0.0` is on the Marketplace, and its major tag
`v1` points at the same commit and publishes and follows a push of the
default branch; the words that sent the chore back on 2026-12-15 say
"Use boomdrivedev/timber-action@v1 in the workflow".

timber signs the publish and each move by the job's workflow identity
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`), and
record 0018 left the policy's signer and acceptance to the change that
writes main's job.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. One job, one step: `boomdrivedev/timber-action@v1`

`.github/workflows/publish.yml` runs on a push to `main`. Its one job,
`publish`, is granted `contents: write` for the version's tag,
`id-token: write` for the drive's store and the signature, and
`packages: write` for GitHub's registry; it runs in the concurrency
group `timber-publish` and cancels none in progress. Its one step is
`boomdrivedev/timber-action@v1` with
`registry: ${{ vars.TIMBER_REGISTRY }}` and
`drive: ${{ vars.TIMBER_DRIVE }}`, and signs as the action's default
signer, `main`.

- Not taken: Boomdrive's hand-written job, which installs Nix, logs in
  to the registry, writes timber's settings and runs both commands. That
  is the duplication the action exists to remove.
- Not taken: the action pinned by its commit. `@v1` is the tag named,
  and it moves with the action's releases.
- Not taken: the registry and the drive written in the workflow. The
  organization's variables hold them for each repository that
  publishes, as Boomdrive's job reads them.
- Not taken: the job in `ci.yml`, which runs on pull requests too; the
  signer's identity names one workflow file on one ref.

### D2. The signer `main` is the workflow `publish` on `main`

`[signers.main]` lists
`https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/main`
with `kinds = ["provenance", "promotion"]`: provenance for the version's
notes, and promotion for the follow's move of each channel.

- Not taken: `kinds = ["provenance"]`. The follow's move would be
  refused, since no signer may claim a promotion.

### D3. A version counts only with `main`'s provenance

`[acceptance]` gives `require = [{ kind = "provenance", signers = ["main"] }]`,
as crew's and Boomdrive's do.

- Not taken: no `[acceptance]`, which requires no claim. A version
  published by hand or from another host would count.

### D4. `root:release` holds the signer and the acceptance

`check-release.sh` fails naming `.config/timber.toml` where
`[signers.main]` is missing, lists another identity than D2's whole, or
gives other kinds; where `.github/workflows/publish.yml` is not in the
tree; and where `[acceptance]` requires no provenance by `main`.
`check-release-cases.sh` plants each break, and both tasks' inputs name
the workflow.

- Not taken: a check of the workflow's YAML. No tool that `devenv.nix`
  pins reads YAML, and the workflow is one step that GitHub reads at
  each push.

### Consequences

- Good: each landing that changes headwater's component is published,
  tagged and followed with no step of headwater's own, and a change to
  how timber publishes is a release of the action.
- Good: the policy's signer cannot drift from the workflow that signs.
- Bad: `v1` moves with the action's releases, so what main's job runs
  changes without a commit of headwater's.
- Bad: no check reads the workflow's steps or permissions; a review
  reads them.
