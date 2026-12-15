# Proposal

## Why

timber's publish names, tags and records each version of headwater from
`.config/timber.toml` (record 0018), and nothing runs it: no workflow of
headwater's publishes a landing of `main`. Main's job runs
`timber publish` and then `timber follow` by one step of timber's own
GitHub Action, `boomdrivedev/timber-action`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`,
`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`). The user,
on 2026-12-13, of a hand-written publish job: "We built a timber GitHub
action for the whole purpose of not having to … have duplicated actions
like this all over the place and workflows all like this all over the
place." timber-action `v1.0.0` is released on the Marketplace, and its
major tag `v1` carries the publish of a push of the default branch, as
the words that sent this chore back on 2026-12-15 say: "Use
boomdrivedev/timber-action@v1 in the workflow".

timber signs the publish and each move by the job's workflow identity
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`), so
the policy lists that identity as its signer `main`, which record 0018
left to the change that writes main's job.

## What Changes

- **`.github/workflows/publish.yml` publishes each landing.** At each
  push to `main`, one job runs one step,
  `boomdrivedev/timber-action@v1`, with the registry and the drive as
  its inputs, from the variables `TIMBER_REGISTRY` and `TIMBER_DRIVE`.
  The action installs timber, checks out the repository, publishes the
  pushed head and follows each version that the publish named. The job
  is granted `contents: write`, `id-token: write` and
  `packages: write`, runs one publish at a time and cancels none, and
  holds no step that installs timber, writes its settings, or runs its
  publish or its follow.
- **`.config/timber.toml` names its signer and its acceptance.**
  `[signers.main]` lists the workflow `publish` on `refs/heads/main` for
  provenance and promotion, and `[acceptance]` requires a provenance that
  `main` signed.
- **`root:release` holds the signer and the acceptance.** It fails
  naming the policy where `[signers.main]` lists another workflow, another
  ref or other kinds, where the workflow it lists is not in the tree, and
  where `[acceptance]` does not require `main`'s provenance.
  `root:release-cases` plants each break.
- **The pages say that `publish` releases headwater.** `CLAUDE.md`'s
  "Releases" section, the head comments of `ci.yml` and
  `.config/timber.toml`, and a record in `docs/adr/`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: the workflow `publish` runs timber's publish and follow of
  each landing by timber's action, and timber's policy names `main` as
  its signer and requires `main`'s provenance.

## Impact

- Files: a new `.github/workflows/publish.yml`; `.config/timber.toml`;
  `check-release.sh` and `check-release-cases.sh`, with their inputs in
  the root's `moon.yml`; the head comment of `.github/workflows/ci.yml`;
  `CLAUDE.md`'s "Releases" section; a new record,
  `docs/adr/0019-headwater-publishes-each-landing-by-timbers-action.md`.
- GitHub: the job reads the organization's variables `TIMBER_REGISTRY`
  and `TIMBER_DRIVE`, which Boomdrive's `publish` reads too.
- Out of scope: an installation of headwater, such as a GitHub release
  that follows a channel, and any channel's own policy. No host takes
  headwater but through Boomdrive's flake at the version's tag, so none
  waits on one.
