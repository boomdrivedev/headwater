---
number: 37
title: A launch names one folder in its parameters
status: proposed
date: 2027-01-02
decision-makers:
- the change a-bump-takes-a-folder's design (D1, D2, D4 and D5)
- its apply stage, which wrote it into `headwater_boomdrive::bump`, `headwater bump` and the prompts of `headwater/bump@2`
---

# A launch names one folder in its parameters

Status: proposed, until the user has seen it as a record. That the plugin
carries the whole update path as one package, with one script, is the rule
`headwaters-plugin-carries-the-whole-update-path-as-one-package`. How a launch
names a folder to that script is its design's own, so cheap to change. Nothing
here is proposed to Boom.

## Context and problem statement

A repository can hold several folders that each pin a tool for themselves, such
as `playgrounds/next` and `playgrounds/beta`, each with its own `flake.lock`
and `.config/headwater.toml`. `headwater bump --repo <folder>` moves the pins
of one. A launch of the kind could not: Flume fills `{{params}}`, the path of
the parameters file, into the kind's command, and no other value of a launch.
So a folder can reach the script only in that file. The bump must then move
that folder's pins and no other's.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. The folder is a fact of each release in the parameters

Each release may hold `folder`, a path inside the repository, beside
`identity`, `version` and `host-steps`. Each release of a launch names the same
folder, or none does, and a launch with none works as it did.

- Not taken: a `{{folder}}` in the kind's command. Flume fills in no such
  value, and every launch without one would need a second kind.
- Not taken: an object around the list, `{"folder": …, "releases": […]}`. The
  list is the form that the inbox gives a launch, and a second form would need
  a reader of its own.
- Not taken: several folders in one launch. Each would need its own settings,
  plan and lines, and a fault in one folder would hold back another.

### D2. The form is judged as the parameters are read, the folder in the checkout

Reading the parameters starts no process. It refuses a `folder` that is no
text, that has an empty part, `.`, `..` or a control character, or that differs
from the first release's. The checkout is asked afterwards, once a conflicting
revision has come in, since the base may have added the folder or removed it.
The bump asks `git ls-files` for the files under the folder, and refuses one
that git tracks no file under. That one question covers a folder that is not
there, a file, a submodule and a link, since git lists nothing under any of
them. Each refusal exits 2.

- Not taken: the file system's word alone that the folder is there. It follows
  a link out of the checkout.

### D4. A move stays inside its folder, and is undone everywhere

After a dependency's moves, the bump asks git for the tracked files changed
outside the folder. Where there is one, the dependency is not moved, and its
line names each such file. Whatever keeps a dependency from its move, the bump
restores the tracked files of the whole repository, where it restored those
under the folder alone. Both hold for `--repo <folder>` too, which runs the
same code.

- Not taken: committing the folder's part alone. The move would then be half
  made, and its checks would test what its package manager never wrote.
- Not taken: letting such a change through. A lock at the root can hold another
  folder's pin, which this launch's judgement does not cover.

### D5. The commit's body names the folder, and its subject does not

The body of a move's commit in a folder begins `In the folder <path>:`, the
path from the repository's root, and then gives the moves. The `fix` stage sees
the commits and not the bump's output, so the body is where its agent learns
the folder.

- Not taken: the folder in the subject. The subject's form is what the bump
  reads back to know its own moves, and a repository's rules for a commit's
  message judge it.

### Consequences

- Good: one launch moves one folder's pins, with the kind's command and version
  as they were.
- Good: a failed move with `--repo <folder>` leaves no change outside the
  folder behind.
- Bad: no capture states `folder`, so no rule starts a bump for a folder by
  itself. Whoever launches the kind writes the folder into its parameters.
- Bad: a package manager that keeps one lock at the repository's root cannot be
  moved from a member's folder. The bump names the file that it changed, and
  such a repository is bumped with no folder.
- Bad: two folders' bumps of one version have commits with one subject. The
  body and the commit's files tell them apart.
