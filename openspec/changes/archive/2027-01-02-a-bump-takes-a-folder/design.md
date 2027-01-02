# Design

## Context

See proposal.md for why. What shapes the approach:

- A command stage of Flume fills in `{{params}}`, the path of the file that
  `flume launch --params-file` gave, and no other value of a launch. A rule of
  a drive's inbox has no key for a launch's own values either. So a folder can
  reach the script only in that file.
- `headwater bump` already takes `--repo`, and every read of a checkout works
  from a folder: `git ls-files` lists the files under it alone, with paths
  relative to it, and the settings are read at `<folder>/.config/headwater.toml`.
- In `plugins/boomdrive/src/bump.rs`, most git calls work on the whole
  repository from any folder: `git status --porcelain`, `git add --update`,
  the merge in `take_in` and its `:(top,literal)` paths. One does not:
  `run` restores a failed move by `git checkout HEAD -- .`, which leaves a
  change outside the folder in place. Tried in a scratch repository on
  2 January 2027.

## Goals / Non-Goals

**Goals:**

- One launch moves the pins of one folder, and no other folder's.
- `headwater bump --repo <folder>` and the fact `folder` run the same code.

**Non-Goals:**

- A bump of several folders in one place.
- A capture or a rule that names a folder (proposal.md, out of scope).

## Decisions

### D1. The folder is a fact of each release in the parameters

`Params::read` reads `folder` beside `identity`, `version` and `host-steps`,
and `Params` gains `folder: Option<String>`. Each release must name the same
one, or none.

```json
[
  {
    "identity": "pkg:github/boomdrivedev/boomdrive",
    "version": "0.71.0",
    "host-steps": "none",
    "folder": "playgrounds/next"
  }
]
```

```sh
flume launch --kind headwater/bump --name boomdrive-0-71-0-next \
  --repository ~/Code/boomdrive-examples --params-file params.json
```

- Not taken: a `{{folder}}` in the kind's command. Flume fills in no such
  value, and every launch without one would need a second kind.
- Not taken: an object around the list, `{"folder": …, "releases": […]}`. The
  list is the form that the inbox gives a launch, and a second form would need
  a reader of its own.
- Not taken: several folders in one launch. Each would need its own settings,
  plan and lines, and a fault in one folder would hold back another.

### D2. The form is judged in `Params::read`, the folder itself in the checkout

`Params::read` stays free of any process. It refuses, with the field
`params[<n>].folder` and these words:

| Given | Words after the field |
|---|---|
| no text | `not text` |
| an empty part, `.`, `..`, a leading or last `/`, a control character | `<the text, quoted> is no path of a folder inside the checkout, such as playgrounds/next` |
| another folder than `params[0]` | `"playgrounds/beta", and params[0] names "playgrounds/next": a bump is for one folder` |
| none, where `params[0]` names one | `absent, and params[0] names "playgrounds/next": a bump is for one folder` |
| one, where `params[0]` names none | `"playgrounds/beta", and params[0] names none: a bump is for one folder` |

Each text is quoted as Rust's `{:?}` quotes it, so a line break never makes a
line of the output.

A new function, `bump::folder(checkout, params) -> Result<PathBuf, Refusal>`,
gives the checkout to move: `checkout` itself where no folder is named, else
the folder in it. It asks `git ls-files -z -- :(literal)<folder>` in
`checkout`, and refuses where no path given begins with `<folder>/`. One
question covers a folder that is not there, a file, a submodule and a link,
since git lists nothing under any of them.

- Not taken: `std::fs::metadata` alone. It follows a link out of the checkout.

### D3. The command takes the revision in first, then goes into the folder

`Command::Bump` in `crates/headwater-command/src/command.rs` calls, in order:
`Params::read`; `take_in` with the checkout of `--repo`, as today;
`bump::folder`; the line `folder <path>` where one is named; and then
`bump::read`, `planned` and `bump::run` with the folder's path in place of
`repo`. `take_in` comes first because the base may have added or removed the
folder. A refusal of the folder is `Ended::Refused`, exit 2, which the kind
takes to `carry`, whose agent stops short to the drive's ops.

`params` and the folder are relative to different places, as today: `params`
to the current directory, the folder to `--repo`.

### D4. A move stays inside its folder, and is undone everywhere

In `carry`, after the moves ran and changed something, the bump asks
`git status --porcelain --untracked-files=no -- :/ ':(exclude).'` in the
folder. At a repository's root it gives nothing. Where it gives a file, the
dependency is not moved: `its moves changed files outside playgrounds/next:
versions.txt`. `run` restores by `git checkout HEAD -- :/`. Both hold for
`--repo <folder>` too, since `run` is one code.

- Not taken: committing the folder's part alone. The move would then be half
  made, and its checks would test what its package manager never wrote.
- Not taken: letting such a change through. A lock at the root can hold
  another folder's pin, which this launch's judgement does not cover.

### D5. The commit's body names the folder, and its subject does not

`carry` asks `git rev-parse --show-prefix` in the checkout that it moves, and
where that is not empty puts `In the folder <path>:` and an empty line before
the moves, with no last `/`. `is_move_subject` reads a subject alone, so a
bump made again still knows its moves. The `fix` stage sees commits and not
the bump's output, so the body is where its agent learns the folder.

- Not taken: the folder in the subject. The subject's form is what the bump
  reads back, and a repository's rules for a commit's message judge it.

### D6. The kind's package keeps its version

`kind.toml` changes in its comment alone, and both prompts gain a paragraph.
The package stays `headwater/bump@2`
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@bae00c4d4aa8`).

### D7. What proves it

By `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`, each
behavior has one test at the cheapest layer:

- The form of `folder`: rows of the one table of refused parameters
  (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`), and one
  property test, since "a folder that is read never leaves the checkout" holds
  for every text (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`).
- What `folder` and `run` do with git: tests in `tests/bump_run.rs`, each in a
  scratch repository.
- That the command puts the parts together: one run of the program.

No test reads a prompt, a page or a record
(`no-task-reads-markdown@a25dda6425d7`); they are read by hand.

## Risks / Trade-offs

- [No capture states `folder`, so no rule starts a bump for a folder by
  itself] → The proposal names it out of scope. Until then a person or an
  agent launches the kind with the folder in its parameters.
- [A package manager that keeps one lock at the repository's root cannot be
  moved from a member's folder] → The bump says which file it changed, and
  such a repository is bumped with no folder.
- [Two folders' bumps of one version have commits with one subject] → The body
  names the folder, and the commit's files show it.
