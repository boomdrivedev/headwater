---
number: 22
title: A tool's archive input is a pin of the tool at the tag its address names
status: proposed
date: 2026-12-16
decision-makers:
- the change headwater-moves-a-tools-archive-inputs-with-its-source's design
- its apply stage, which wrote it into `headwater_core::flake`
- boomdrive-design's ruling on Boom's batch 266, that the reading takes a
  file named for its component, written by the change
  an-archive-named-for-its-component-reads-as-a-pin
---

# A tool's archive input is a pin of the tool at the tag its address names

Status: proposed, until the user has seen it as a record. That
Boomdrive's flake takes each family tool's command line as the archive
its merge checks built, named by the tool's version, is the accepted
invariant `the-flakes-set-is-each-tool-at-a-release-tag`; that the bump
moves each pin to its dependency channel's head and the check refuses a
pin the channel never held is the accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`.
How the flake description reads, claims and moves such an input is the
change's design's own (D1 to D4), made on the rules written, so cheap
to change. That the reading also takes a file named for its component,
where the binding names that repository, so that Boomdrive's closed
`boomdrive` binary reads as boomdrive-cloud's pin, and that a GitHub
release's file stays unread, is boomdrive-design's ruling on Boom's
batch 266; how the reading knows the component is the change
an-archive-named-for-its-component-reads-as-a-pin's own (its D1 and
D2). It is proposed to Boom as the decision
`a-tools-archive-input-is-a-pin-of-the-tool-at-the-tag-its-address-names`.

## Context and problem statement

A tool's archive input is a `flake = false` input whose address on
timber's registry names the tool's version:

```nix
inputs.flume-aarch64-darwin = {
  url = "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz";
  flake = false;
};
```

Nix records it as
`{"flake": false, "locked": {"narHash": "…", "type": "tarball", "url": "…"}, "original": {"type": "tarball", "url": "…"}}`;
an address that is no archive's is of type `file`. `NixLock::declaration`
gave an identity only to an input of type `github` (C.2), so the flake
description reported this one unread, naming its type: no scan offered
its next version, the check held no pin of it, and the bump could not
move it.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. An archive input is known by its address's form and its node

`NixLock::declaration` reads as an archive input each input whose node
records `"flake": false`, whose original is of type `tarball` or `file`,
and whose `url` is `https://<host>/<root…>/<owner>/<repo>/<tag>/<file>`
with no query or fragment: `<tag>` is read by `TagScheme::of_ref`, and
`<file>` begins with `<repo>-`, or with `<component>-` where the
`[[timber]]` entry of the binding that names `pkg:github/<owner>/<repo>`
closest (`Config::timber_for`, record 0009) names `<component>`. The
parts before the last four are the registry's host and root, which
timber names `<host>/<root>`. Every other input not on GitHub is
unread, its reason naming its type. `NixLock::archives` says whether a
lock's description reads archive inputs: `FLAKE`'s does, `DEVENV`'s
does not.

Each family tool's policy names its archives `<tool>-<system>.tar.gz`
(sluice's `.config/timber.toml`), so the file named for the repository
holds for each. A repository that publishes more than one component
names each component's files for the component: Boomdrive's closed
`boomdrive` binary is boomdrive-cloud's component `boomdrive`, its file
`boomdrive-<system>.tar.gz` at a tag such as `boomdrive-v1.4.0`. The
timber lookup finds that component's channel only where the binding's
entry names the component, so the reading takes the component from that
same entry:

```toml
[[timber]]
identities = ["pkg:github/boomdrivedev/boomdrive-cloud"]
channel = "stable"
component = "boomdrive"
```

So `reading::Description` is `fn(&Files, &Config)`: `read_repository`
passes each description the binding that it read, the two Nix locks'
read it, and every other description reads the files alone.

- Not taken: a `[[timber]]` entry names the registry's host and root. A
  registry that moves would need every consumer's binding changed.
- Not taken: the component that the tag's prefix names, as `boomdrive`
  of the tag `boomdrive-v1.4.0`. A GitHub release of a repository that
  tags each component,
  `https://github.com/acme/tools/releases/download/cli-v1.2.3/cli-x86_64-linux.tar.gz`,
  would read as `pkg:github/releases/download`.
- Not taken: any file, where an entry names `pkg:github/<owner>/<repo>`.
  The file would name no component, and a file of another component of
  the repository would read as the binding's.
- Not taken: the flake description parses `.config/headwater.toml` from
  the files itself. The binding would be read twice, and a file that
  does not parse would be refused in one reading and not the other.
- Not taken: the host `registry.timber.dev` alone. A timber registry is
  any `<host>/<root>` (timber's `[store] registry`), so another drive's
  registry would go unread.
- Not taken: any `tarball` or `file` input whose address holds a
  version. A GitHub release's file,
  `https://github.com/acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz`,
  would be read as `pkg:github/releases/download`. Its file is named for
  neither the repository `download` nor a component that an entry names
  for it, since no entry names `pkg:github/releases/download`, so it
  stays out.
- Not taken: an archive input only where the lock also holds the tool's
  source on GitHub. A tool with no modules or plugins in the flake would
  have no source input, and its archives would go unread.

### D2. An archive input is a declaration of its tool, pinned at its tag

Its identity is `Identity::github(owner, repo)`, its `upstream` the
same, its pin the version `<tag>` spells and its tag scheme the tag's
prefix, as an input on GitHub has. Its `says` is the address, its label
the input's name, its location `flake.lock#/nodes/<node>`, and its
`revision` none, since an archive is no commit. So the binding's
`[[timber]]` prefix `pkg:github/boomdrivedev/` names its channel,
`Deps::merge` makes it one dependency with the tool's source input, and
the dependency's pin is the oldest of theirs.

- Not taken: an identity of the archive's own, as
  `pkg:generic/flume-aarch64-darwin`. It would take no channel from the
  binding, and the bump would move it apart from the source.

### D3. Its claims are the lines that hold its address's last four parts

`NixLock::archive_claims` gives each line of `flake.nix` that holds
`/<owner>/<repo>/<tag>/<file>` as the lock records it, read with regard
to case.

- Not taken: the whole address. `flake.nix` may write
  `tarball+https://…` where the lock records `https://…`, and the last
  four parts are the same in both.
- Not taken: read without regard to case, as a GitHub URL is. A
  registry's path may tell case apart, and the lock records the path as
  `flake.nix` gives it.

### D4. The move of an archive input is the move of an input at a tag

`NixLock::describe_move` takes the ref to replace from the
declaration's kind: for an input on GitHub, the text of `says` after its
last `/`, as record 0005 has it; for an archive input, its address's
`<tag>`. The tag it moves to, the edit and the lock are record 0005's
`tag` and `edit_and_relock`. The pattern
`([/=])<tag>([^A-Za-z0-9._@+-]|$)` meets the address's tag first, as
`/v0.56.0/`, before any later part of the line:

```sh
sed -i.orig -E -e '44s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' flake.nix && rm flake.nix.orig && nix flake lock
```

Each archive input spells its own move, and the bump runs each, so
`nix flake lock` runs once for each input, locking the one input it
changed.

- Not taken: one move for each dependency, joining the edits of all of
  its inputs before one `nix flake lock`. describe-move spells one
  declaration's move (66), the capture and the bump list a dependency's
  moves as its declarations spell them, and each lock fetches only the
  one input its edit changed.

### Consequences

- Good: a tool's source input and its archive inputs are one dependency,
  held to the tool's channel and moved to its head with no rule of
  their own, and an archive input spells its edit exactly as an input
  at a tag does.
- Good: devenv's lock reads no archive input, so `devenv.yaml` gains no
  claim that no change has tested.
- Bad: headwater reads one form of timber's address, which timber does
  not serve yet. Once timber's code serves it, the reading is taken from
  timber's code (`a-rule-two-tools-apply-has-one-owner`).
- Good: Boomdrive's closed `boomdrive` binary reads as boomdrive-cloud's
  pin at the tag its address names, held to the channel of its component
  and moved to its head as any archive input.
- Bad: a binding that names boomdrive-cloud with no `component` leaves
  the closed binary unread, naming its type; the timber lookup could not
  find that component's channel either.
- Bad: a tool of four inputs runs `nix flake lock` four times in a bump;
  each run is short and fetches one input.
