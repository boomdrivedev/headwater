#!/bin/sh
# root:commits: every commit since the newest release tag is a
# Conventional Commit by .versionrc, every commit where there is none,
# since git-cliff, in timber's publish, names each version from them and
# renders its notes (cliff.toml). It runs the commit-msg hook's convco,
# the one devenv.nix asserts, with the hook's one flag, --config
# .versionrc, so the hook and the gate give one verdict on each message
# (tools-at-their-pinned-versions). Merge commits are not checked.
#
# The newest release tag is the newest v<major>.<minor>.<patch> by
# version. timber's publish tags a commit that main landed, so
# <tag>..HEAD is what main took since and the candidate's own commits.
# check-commits-cases.sh holds it.
set -eu

last=$(git tag --list 'v*' --sort=-v:refname |
  grep -E -x -m 1 'v[0-9]+\.[0-9]+\.[0-9]+' || true)
exec convco check --config .versionrc ${last:+"$last..HEAD"}
