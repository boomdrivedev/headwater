# Design

## Context

See proposal.md for why. `.config/timber.toml` declares headwater as one
component that packs no output, over what its package is built from,
with the prefix `v` and `cliff.toml`'s bump, and `root:release` holds it
(record 0018). It names no signer and no acceptance.

`boomdrivedev/timber-action@v1` points at `233f1f4`, as `v1.0.0` does.
On a push of the default branch it installs timber, checks out the
repository with every commit and tag, logs in to the registry, writes
timber's settings with `[signing]` naming its input `signer`, `main` by
default, and runs `timber publish <head> --branch <default branch>
--drive <drive> --json` and then `timber follow` of each version the
publish named. Its inputs are `registry`, required, and `drive`, which a
push requires; the job grants `contents: write` for the tag,
`id-token: write` for the store and the signature, and
`packages: write` for GitHub's registry. Its README gives main's whole
publish job as that one step with a concurrency group `timber-publish`
that cancels none in progress.

Boomdrive's `publish` writes the same job by hand, reading the
organization's variables `TIMBER_REGISTRY`, `ghcr.io/boomdrivedev/timber`,
and `TIMBER_DRIVE`. crew packs no output, as headwater does, and its
policy lists `[signers.main]` by its release workflow on
`refs/heads/main` with `kinds = ["provenance", "promotion"]`, and
requires `main`'s provenance in `[acceptance]`.

## Goals / Non-Goals

**Goals:**

- Each landing of `main` that changes headwater's component is
  published, tagged and followed, signed by `main`'s workflow identity.
- The workflow is timber's action and nothing beside it.
- A check holds the policy's signer to the workflow that signs.

**Non-Goals:**

- An installation, or a channel's own policy.
- A check of the workflow's YAML.

## Decisions

### D1. One job, one step: `boomdrivedev/timber-action@v1`

`.github/workflows/publish.yml` runs on a push to `main`. Its one job,
`publish`, runs on `ubuntu-latest`, is granted `contents: write`,
`id-token: write` and `packages: write` (the workflow grants
`contents: read`), runs in the concurrency group `timber-publish` with
`cancel-in-progress: false`, and has the one step
`uses: boomdrivedev/timber-action@v1` with
`registry: ${{ vars.TIMBER_REGISTRY }}` and
`drive: ${{ vars.TIMBER_DRIVE }}`. The signer is the action's default,
`main`.

- Not taken: Boomdrive's hand-written job, which installs Nix, logs in
  to the registry, writes timber's settings and runs both commands. That
  is the duplication the action exists to remove.
- Not taken: the action pinned by its commit. The user named `@v1`, the
  major tag that the action's releases move.
- Not taken: the registry and the drive written in the workflow. The
  organization's variables hold them for each repository that publishes,
  as Boomdrive's job reads them.
- Not taken: the job in `ci.yml`. A workflow of its own is named once
  by the signer's identity, and `ci.yml` runs on pull requests too.

### D2. The signer `main` is the workflow `publish` on `main`

`[signers.main]` lists
`https://github.com/boomdrivedev/headwater/.github/workflows/publish.yml@refs/heads/main`
with `kinds = ["provenance", "promotion"]`: provenance for the version's
notes, which carry a provenance claim of their own, and promotion for
the follow's move of each channel
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

- Not taken: `kinds = ["provenance"]`. The follow's move would be
  refused, since no signer may claim a promotion.

### D3. A version counts only with `main`'s provenance

`[acceptance]` gives `require = [{ kind = "provenance", signers = ["main"] }]`,
as crew's and Boomdrive's do.

- Not taken: no `[acceptance]`, which requires no claim. A version that
  a host key or a person published by hand would count.

### D4. `root:release` holds the signer and the acceptance

`check-release.sh` fails naming `.config/timber.toml` where
`[signers.main]` is missing, lists another identity than D2's, or gives
other kinds; where the workflow it lists is not in the tree; and where
`[acceptance]` requires no provenance by `main`. The identity is
compared whole, so another repository, file or ref fails. The check
reads `.github/workflows/publish.yml` only for whether it is there, and
its task's inputs name it. `check-release-cases.sh` plants each break.

- Not taken: a check of the workflow's YAML. No tool that `devenv.nix`
  pins reads YAML, and the workflow is one step; GitHub reads it at each
  push.

## Risks / Trade-offs

- A landing that GitHub runs no workflow for publishes nothing until the
  next push to `main`, whose publish names a version from every commit
  since the newest tag.
- `v1` moves with the action's releases, so a release of the action
  changes what main's job runs without a commit of headwater's.
