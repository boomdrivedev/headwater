# Design

## Context

`check::check` in `crates/headwater-command` parses the binding, takes one `Reading` of the checkout, asks the channels of `check::asks` and hands the answers to `check::judge` in `crates/headwater-core`. The ten dependency descriptions read through `Files`, which lists what git tracks and reads each file's bytes from the checkout; `Files::inline` already gives them another source. The flake readers take the binding too, since a `[[timber]]` entry's `component` decides whether an archive input is a pin of its tool.

Bound by `dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`, point 3, and `a-gate-check-fails-what-it-cannot-read`.

## Goals / Non-Goals

**Goals:** one comparison of two readings made by the same descriptions; nothing passes that a check without `--base` refuses, unless the base's own files show the pin there.

**Non-Goals:** a merge base, a list of allowed pins, a settings key, or any store of what the base held.

## Decisions

### D1. The base is a third source of `Files`

`Files::at(root, revision)` resolves `<revision>^{commit}` by `git rev-parse --verify`, lists `git ls-tree -r -z` and reads a blob by its object name with `git cat-file blob` only when a description asks for it. Each runs with `--no-optional-locks`, `-C <root>` and `GIT_NO_LAZY_FETCH=1`, so a partial clone reaches no remote. `ls-tree` run in a folder gives that folder's paths, as `ls-files` does, so locations match. A revision that begins with `-` is refused before git sees it.

`text` gives an `Option`, and a missing object must not pass for a missing file. So the view keeps the first read that failed, and the reading of the base ends in an error where there is one. The command prints `the base <revision> cannot be read: <why>` and exits 2, before any channel is asked.

Not taken: a temporary worktree or `git archive`, which write; and git as a library, a new dependency for three commands.

### D2. Both sides are read under one binding

The checkout's `Config` gets the base's as its fallback, a field that no file sets. `dependency_channel` and `timber_for` ask the fallback only where no entry of either kind in the checkout's own names the identity. The bound descriptions become the union of the two. The base's files and the checkout's are then both read under this binding.

So a producer that the change takes out keeps the base's channel and its `component`, its archives are still read as pins, and `scope` finds its unread declarations, all without a second path through the judgement. And a component that the change adds reads the same archive on both sides, so a standing archive is no new pin.

A base with no settings file gives no fallback and no union, since it named nothing: the repository's first settings file reads what that file binds. Settings of the base that are refused give no fallback either, and every pin is new. The same holds where the base's `.config` is a link, which hides what the file says. Not taken for that case: exit 2, which would stop the very change that mends the file.

Without `--base` there is no fallback, and nothing of a reading changes. `scan`, `capture` and `bump` never set one.

### D3. How a pin is matched

Per dependency, by identity: first each pin with the base's at the same location, where the two are the same version; then each pin left with a pin of the base left, at the same version, anywhere. What still has a pin of the base at its own location moved, and the rest are new. Each pin of the base is used once, so the number of refused pins at a version never grows unseen. The location alone would not do: those of workflows, `go.mod`, `.tool-versions` and container files are line numbers.

"The same version" is what the channel is asked about: the version by the dependency's version rules for a timber channel, the recorded commit for a branch. Where one side has neither, the declarations' `says`, pin and recorded commit must be equal.

### D4. The settings win over the match

With the pins matched, a dependency whose channel in the base's own settings is another than the effective one, or that the checkout's own settings do not name while the base's do, has its standing pins turned from held by the base to new, with both channels as the reason. A moved pin stays moved and carries the reason too. A dependency that the base's settings do not name is untouched by this step, which is what makes the first day green. `DependencyChannel`'s equality decides, so another `component` or another kind of entry is another channel.

### D5. The shape of the answer

`Check` gains `base: Option<BaseCheck>`: `revision`, `commit`, `channels` (each `identity`, `from`, `to` or null), `descriptions` taken out, `settings_unread` with why where the base's settings are refused, and `unread`, the base's declarations in scope that did not parse, as location and reason. `PinCheck` gains `base: Option<PinBase>`: `state` (`new`, `moved`, `held_by_base`), `from` (`pin`, `revision`), `settings` (`from`, `to`) and `fails`. `Counts` gains `held_by_base: Option<usize>`, the refused and unreached pins that the base holds; `refused` and `unreached` still count every such pin. All are left out of the JSON where there is no base, so today's document stays byte for byte.

`PinCheck::fails` and `Check::passed` read the same answer. The JSON keeps the order of the reading.

### D6. The text

`flume 0.32.0 at flake.lock#/nodes/flume, timber stable: refused: flume's stable never held 0.32.0; its head is 0.31.2` stays the line. With `--base` the state stands before the verdict: `…, timber stable: new: refused: …`, `…: moved from 0.31.2: refused: …`, `…: held by the base: refused: …`. A reason from the settings follows the state: `new, since the change moves its channel from timber beta to timber stable` or `new, since the change takes it out of .config/headwater.toml`.

The pins are sorted by a stable sort into failing, not held but standing, and the others, with or without `--base`: one order is simpler to read and to test than two. After the pins come the changes of the settings, what of the base did not parse, the unread declarations as today, and the counts, whose line with `--base` ends `; 1 refused or unreached pin is held by the base and fails nothing`.

### D7. An unread declaration still fails

The check cannot show that an unread declaration stands as it did, and `a-gate-check-fails-what-it-cannot-read` fails what cannot be judged. So one that is unread on both sides stays red. Comparing its text on both sides would be a rule of its own.

## What design must rule

These are held by no code here, and the stage's report names each.

1. **A bolt's channel in a file that lands on main.** A change that names `alpha/<name>` and pins a version that `alpha/<name>` held is named as a moved channel, and passes. Whether main refuses such a channel is a rule on the channel's name.
2. **A producer that leaves in two steps.** The change that takes a producer out holds its pins to the base's channel. The next change has a base that names nothing, so its pins are held to nothing. Closing that needs a rule on which producers a repository must name.
3. **A producer that leaves a channel that cannot be asked.** Such a pin is unreached, so taking the entry out is red, though moving it to a channel that holds the pin passes.
4. **A producer that never released on its channel.** It stays `unreached`. The words we would give it: `not yet: <repository> has released nothing on <channel>; the pin <version> cannot have come from it`, told apart from a misspelt channel by the producer's policy. Whether that is red is design's.

## Risks / Trade-offs

- [The base named is behind or ahead of what the change is merged into] → The check compares with the revision it is given. The gate names the head that it merges into; the site's page says so.
- [A pin moved to a refused version in one place while the same version left another place reads as held by the base] → The count of such pins did not grow, and it cannot be told from a renamed file.
- [A symbolic link, or a file that a git filter changes, reads differently from the base] → Its pin matches nothing and counts as new, the strict side.
- [A description taken out because its files cannot be read stays red in that change] → It is named as taken out, and it is the same strictness as for a producer.

## Migration Plan

Nothing to migrate: a gate that calls `headwater check` without the flag sees another order of the text's lines and nothing else. Taking the flag back is a revert.
