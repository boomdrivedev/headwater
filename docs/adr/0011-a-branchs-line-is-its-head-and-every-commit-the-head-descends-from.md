---
number: 11
title: A branch's line is its head and every commit the head descends from
status: proposed
date: 2026-12-12
decision-makers:
- the change each-pin-is-held-to-its-dependency-channel's design
- its apply stage, which wrote it into `headwater_lookups::git`
---

# A branch's line is its head and every commit the head descends from

Status: proposed, until the user has seen it as a record. That each pin
on a consumer's main is an artifact its dependency channel has held is
the accepted invariant `each-pin-on-main-is-on-its-dependency-channel`;
what a branch held, and how GitHub is asked, is the change's design's
own (D3), made on the rules written, so cheap to change. It is proposed
to Boom as the decision
`a-branchs-line-is-its-head-and-every-commit-the-head-descends-from`.

## Context and problem statement

A pin of a dependency whose dependency channel is a `[[git]]` entry is
the commit its lock records: `flake.lock`'s locked `rev`, or the commit
after `#` in `Cargo.lock`'s source. The schema sets' branches are
written one commit on the last by their installation. headwater reaches
GitHub through `gh`, signed in as the asker, and runs a program through
the `Run` seam, which its tests answer from recordings.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The head and every commit it descends from

A branch held a commit where the commit is the branch's head, or a
commit the head descends from. The branch lookup,
`headwater_lookups::git`, runs `gh api
repos/<owner>/<name>/branches/<branch>` for the head, and `gh api
repos/<owner>/<name>/compare/<branch>...<commit>` for each commit:
GitHub's `status` of `identical` or `behind` puts the commit on the
line, and `ahead` or `diverged` puts it off.

- Not taken: the branch's first-parent line, the commits the branch
  itself pointed at. GitHub answers it only commit by commit, and the
  branches the check holds are written one commit on the last, so the
  two agree there.
- Not taken: a fetch of the branch into a scratch clone, read with
  `git merge-base --is-ancestor`. It fetches history on each run where
  one request for each pin answers.

### D2. What GitHub does not know

The branch is read first. A comparison GitHub answers `Not Found` after
the branch was read is a commit GitHub does not know in that repository,
off the line. A branch or a repository GitHub does not know, `gh` not
found or not signed in, and an identity that names no repository on
GitHub are each unreached, with `gh`'s or GitHub's words.

- Not taken: every `Not Found` unreached. A pin at a commit no branch
  holds would fail as unreached, which says the channel could not be
  asked, where the channel answered.

### D3. Only the owner, the name, the branch and the commits

GitHub is sent the owner, the name, the branch and each commit asked
about, and nothing else of the checkout. Each distinct channel is asked
its head once a run, and each distinct commit once.

### Consequences

- Good: one request for each branch and one for each commit answers the
  check, with the asker's own sign-in.
- Bad: a commit merged into the branch that the branch never pointed at
  is on its line. The branches the check holds are written only by an
  installation, one commit on the last; a branch written otherwise would
  need the first-parent line.
- Bad: each pin costs a request against the asker's GitHub rate limit.
