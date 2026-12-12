## REMOVED Requirements

### Requirement: Main's tree names no release

**Reason**: No file of the tree carries a version, not even `0.0.0`
(`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`), and no script
writes one.
**Migration**: `versioning`'s "No file of the tree carries headwater's
version". `set-version.sh`, `check-versions.sh` and the task
`root:versions` are removed, and no task checks the manifests.

### Requirement: A release is cut from its release commit

**Reason**: A version's tag names a commit that main landed, which
timber published, and no commit writes a version
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
git-cliff names each version in timber's publish
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
**Migration**: `versioning`'s "The tree makes no version, no tag and no
release". `release-commit.sh`, `check-release.sh`, the task
`root:release` and CI's `version`, `binaries` and `release` jobs are
removed.
