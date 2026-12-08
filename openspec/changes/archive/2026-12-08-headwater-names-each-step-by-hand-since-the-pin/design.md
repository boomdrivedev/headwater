## Context

A scan asks each dependency's release lookups in `headwater::scan::ask`.
GitHub's releases come with their bodies as the notes of the notes
lookup `github-release`, and timber's with the notes of `timber`. Each
release a lookup lists carries its notes in `Listed::notes`, every
release listed, the prereleases a report leaves out among them.
`headwater_core::report::derive` merges each version's accounts into
`Merged` and builds each release in `Context::release`, which cuts the
notes to the portion asked for (12). The plugin's `capture` builds one
offer from one `ReleaseReport`, and its `facts` adds `move` and the
`upstream-` facts to the release's own (71, 72).

The family writes each step that a host takes by hand in one section of
its notes. boomdrive's and crew's `cliff.toml` print, after git-cliff's
groups:

```markdown
### Moving a host

- Move queue.toml to sluice.toml on each host. ([1a2b3c4](https://github.com/boomdrivedev/sluice/commit/1a2b3c4))

### Tools
```

one item for each footer `Host-move: <the step>` of a commit of the
release, the footer's lines joined into one, or the one line `A host
takes no step by hand to move to this release.`

See proposal.md for why; the requirements are the specs of this change.

## Goals / Non-Goals

**Goals:**

- A program that matches a capture's facts can tell, without reading any
  notes, whether any release from the pin up to the captured one names a
  step that a host takes by hand, or whether some notes could not be
  read.
- The agent that takes the release finds each step as upstream wrote it,
  and which release named it, in the capture's raw material.

**Non-Goals:**

- Judging a step, or whether a repository's change meets it: the agent
  stage does that (`an-update-lands-with-no-agent-only-where-no-release-asks-a-step-by-hand`).
- Reading any notes a lookup does not already give with its listing, or
  asking any lookup again.

## Decisions

### D1. A step is a list item under the heading `Moving a host`

`headwater_core::host_steps::steps_named(notes: &str) -> Vec<String>`
reads the notes line by line, a line's `\r` dropped:

- A heading is a line of one to six `#` and a space. The section opens
  at a heading whose text, trimmed, is `Moving a host` in any ASCII case,
  and ends at the next heading of any level or at the notes' end. Notes
  may hold several such sections; each is read.
- Inside a section, each line that starts with `- `, `* ` or `+ `, with
  no indent, is one step: the rest of the line, its trailing whitespace
  trimmed, as written. The commit link the family adds stays in the step.
- Every other line names no step: a blank line, prose such as the
  family's `A host takes no step by hand to move to this release.`, and
  an indented line.

Ways not taken:

- The commits' `Host-move` footers: headwater reads releases, never an
  upstream's commits, and a lookup learns only identities and versions
  (37).
- A model that reads any notes for a step: no model reads notes inside
  headwater (11).
- A fact a lookup gives as upstream states it (72): no lookup gives one.
  GitHub's release has no field for a step, and timber's index none.

### D2. The span is every listed release from the pin up to the release

For a release `R` newer than the pin `P`, the span is each `Merged`
whose version is newer than `P` and older than or the same as `R` by
the dependency's version rules (6), oldest first. It reads the merged
releases, not the report's `newer`, so a prerelease the report leaves
out (8) and a withdrawn release still give their steps. A release whose
order against `P` or `R` is undecided is in no span, and a release
given apart as undecided (7), or as the newest of an unknown pin,
carries no `host_steps`.

Way not taken: the releases the report holds. A step that
`1.1.0-rc.1` names would be lost to `1.1.0` wherever the tier asks for no
prereleases.

### D3. Steps are read from the notes whole

`dependency_report` reads each merged release's steps once, from the
`NotesAnswer` each account carries, before `notes_report` cuts a
portion. A portion asked for never hides a step (12).

### D4. The report's `host_steps`

`ReleaseReport` gains, beside `facts` and `upstream_facts`:

```rust
/// The steps that a host takes by hand, named by the notes of each
/// release from the pin up to this one; none for a release that is not
/// newer than a known pin.
pub host_steps: Option<HostSteps>,

pub struct HostSteps {
    /// The version of each release in the span, oldest first.
    pub releases: Vec<String>,
    /// Each step, oldest release first, then in its notes' order.
    pub named: Vec<NamedStep>,
    /// Each release in the span whose notes a lookup could not read.
    pub unread: Vec<UnreadNotes>,
}
pub struct NamedStep { pub version: String, pub lookup: String, pub step: String }
pub struct UnreadNotes { pub version: String, pub lookup: String, pub reason: String }
```

In JSON:

```json
"host_steps": {
  "releases": ["0.97.5", "0.98.0"],
  "named": [
    { "version": "0.97.5", "lookup": "github-release",
      "step": "Move queue.toml to sluice.toml on each host. ([1a2b3c4](https://github.com/boomdrivedev/sluice/commit/1a2b3c4))" }
  ],
  "unread": []
}
```

Each account of a merged release gives its steps: a text's
`steps_named`, nothing for `WroteNothing` or for an account with no
notes, and one `UnreadNotes` for `Unread`. A step that two lookups give
alike for one release is named once, by the first lookup in the
accounts' order. The report only gains a field (35), and the derivation
stays a function of the reading, the answers and the options (32).

Ways not taken: a fact in `facts`, since headwater reads none of its
own facts from notes (71); an entry in `upstream_facts`, which holds what
one lookup gives of one release (72), while the span holds several
releases.

### D5. The fact `host-steps`, with `unread` first

`HostSteps::fact(&self) -> serde_json::Value` gives `"unread"` where
`unread` is not empty; else the list of each `named` step's text, each
once, in order; else `"none"`. weir refuses a list of no values (weir
C.9), so `none` is a word, as the `advisories` fact's is. The name is of
weir's stated sort, lowercase with a hyphen.

`unread` comes before the steps: a list would read as every step since
the pin while a release's notes are unknown. A rule matches `none` alone
to land with no agent, and the agent reads both lists in
`release.json`.

Way not taken: the steps where any are named, and `unread` only where
none is. A program would read a partial list as whole.

### D6. The plugin states the fact and computes nothing

`plugins/boomdrive`'s `facts` inserts `host-steps` from
`release.host_steps`'s `fact()`. A capture is only made of a release in
`newer`, so `host_steps` is there. A release with none would be a fault
of the core: the capture fails, naming the release, as a capture with no
date does. `release.json`, the release serialised whole, gives
`host_steps` with no change to the raw material (section 9). The
completion is unchanged: unread notes fail no dependency (55).

### D7. One property test for the section's reading

The section's reading holds for every notes text, so it is one property
test (`a-rule-over-every-input-is-one-property-test`) with `proptest`, a
dev-dependency of `headwater-core` only. It generates steps and the text
around them, other sections, prose, blank lines, CRLF and a heading's
level and case, writes the notes, and finds `steps_named` gives the
generated steps in order. The span, the unread notes and the fact are
scenario tests in `crates/headwater-core/tests/report.rs`, and the offer
in `plugins/boomdrive/tests/capture.rs`, held to weir's conformance pack.
Each test gives its notes as a Rust string, and no test reads a Markdown
file of the tree (`no-task-reads-markdown`).

## Risks / Trade-offs

- [A step written over several lines by hand, or in a form other than
  the family's section, is not named whole] → The family's notes print
  each step on one line, and the capture's raw material holds the
  captured release's notes whole. An ecosystem whose releases name no
  such step names none, and a major release goes to an agent's work by
  the drive's rule.
- [A lookup that lists only the newest releases leaves an older release
  of the span out] → The span is what the lookups list, as the report's
  newer releases are (8). `host_steps.releases` names each release the
  span holds, so an agent sees which notes were read.
- [Notes edited upstream after a capture change its steps] → Each scan
  reads the notes again (54), and a capture made later reads them again.
