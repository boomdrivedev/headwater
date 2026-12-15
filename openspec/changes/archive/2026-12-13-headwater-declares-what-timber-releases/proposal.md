# Proposal

## Why

headwater makes no version of its own. No file of its tree carries one,
and timber's publish names, tags and records each version of a landing
on `main` (`no-file-of-a-tree-carries-a-version@18dd08b92756`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
timber reads what it releases from `.config/timber.toml` at a landed
revision (`the-policy-is-read-from-a-landed-revision@eb34397cb996`), and
headwater's tree holds no such file. So timber takes the whole tree as
one component, `repository`, under its given rule. Then a landing of the
site, the specs or the records alone makes a version, and a breaking
change makes headwater 1.0.0. Main's job that runs `timber publish` and
then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`) needs
the policy to name headwater first.

## What Changes

- **`.config/timber.toml` declares headwater as one component.** Its
  name is `headwater`. It packs no output: each host takes headwater
  through Boomdrive's flake at the version's tag, with its Boomdrive
  plugin from the same tagged tree, so a version is a name and a tag.
  Its paths are what the flake's package is built from: the manifests
  and the lock of the Cargo workspace, the folders of its members
  (`crates/**` and `plugins/**`), the flake and its lock, and each file
  that `flake.nix` reads, `.prototools` among them. Its prefix is `v`,
  as each of headwater's tags has been. Its `[version]` gives the bump
  that `cliff.toml`'s `[bump]` gives: a feature bumps the minor version,
  and a breaking change bumps the minor version while the major version
  is 0.
- **`root:release` holds the policy to this.** It reads
  `.config/timber.toml`, the workspace's members in `Cargo.toml` and the
  files that `flake.nix` reads, and fails naming each break.
  `root:release-cases` plants each break in a scratch copy and checks
  that `root:release` fails over it.
- **The pages say what the policy declares.** `CLAUDE.md`'s "Releases"
  section and the layers' table name the policy and its check, and a
  record in `docs/adr/` keeps the decision.

`main` already reaches `v0.4.0`, headwater's newest tag, by the merge
that keeps the tree (`chore(root): merge v0.4.0, so timber's first
publish counts from it`). So timber's first publish of headwater counts
from `v0.4.0`, and this change makes no merge.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: timber's policy declares headwater as one component,
  with its outputs, its paths and its prefix, and gives headwater's
  bump.

## Impact

- Files: a new `.config/timber.toml`; `check-release.sh` and
  `check-release-cases.sh`, with their tasks in the root's `moon.yml`;
  the comment of `.moon/workspace.yml` and `CLAUDE.md` that list the
  root's fast tasks; `CLAUDE.md`'s "Releases" section; a new record,
  `docs/adr/0018-headwater-is-one-timber-component-over-what-its-package-is-built-from.md`.
- Other repositories: Boomdrive's set takes headwater at its tag, as
  before. timber reads the new policy once it lands on `main`.
- Out of scope: the signer of main's job (`[signers.main]`), the claims
  that accept a version (`[acceptance]`), and any installation, such as
  a GitHub release that follows a channel. They wait on the change of
  bolt `headwater-publishes-through-timbers-action` that writes main's
  job, which runs `timber publish` and `timber follow` by timber's own
  action. Until that job runs, nothing publishes headwater.
