---
number: 12
title: The check fails a pin it cannot show held, and asks nothing of an unbound one
status: proposed
date: 2026-12-16
decision-makers:
- the change each-pin-is-held-to-its-dependency-channel's design
- its apply stage, which wrote it into `headwater_core::check` and `headwater check`
- boomdrive-design's ruling (batch 266), and the change the-pin-check-scopes-by-the-repositories-the-binding-names's design (D1 to D5), for the scope of D2's unread declaration
---

# The check fails a pin it cannot show held, and asks nothing of an unbound one

Status: proposed, until the user has seen it as a record. That each pin
on a consumer's main is an artifact its dependency channel has held is
the accepted invariant `each-pin-on-main-is-on-its-dependency-channel`;
that a check a gate requires fails each thing in its scope that it
cannot read is the accepted invariant
`a-gate-check-fails-what-it-cannot-read@8591711fbf84`. That the check's
scope is set by the repositories that an unread declaration's address
names is boomdrive-design's ruling (batch 266). What `headwater check`
does with a pin it cannot judge, with a dependency no entry names, and
how it reads an unread declaration's address, is the designs' own
(each-pin-is-held-to-its-dependency-channel D4;
the-pin-check-scopes-by-the-repositories-the-binding-names D1 to D5),
made on the rules written, so cheap to change. The Boom decision
`headwater-check-fails-a-pin-it-cannot-show-held-and-asks-nothing-of-an-unbound-one`
that this record was proposed as was withdrawn into the invariant
`a-gate-check-fails-what-it-cannot-read`, and Boom takes no claim of
this record's own.

## Context and problem statement

`headwater check` is a required check of a consumer's main gate. Some
pins give nothing a channel can be asked about: a pin of a timber
channel at a branch or a revision, whose version is unknown, and a pin
of a branch whose lock records no commit. Some channels cannot be asked:
no timber serving process answers, or `gh` is not signed in. And many of
a consumer's dependencies are third parties' packages, which no
`[[timber]]` or `[[git]]` entry names. And a dependency description
can fail to read a declaration, as a `Cargo.lock` that does not parse,
which may hold the pin of a producer the binding names, or a flake input
of type `tarball`, which is often a third party's archive and is
sometimes a producer's.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. A pin it cannot show held fails the check

A pin that gives nothing to ask about is refused, naming why: its pin
unknown for a timber channel, naming the ref or revision, or its commit
not recorded for a branch. A pin whose channel cannot be asked is
unreached, naming the lookup's words, as the address of timber's serving
process and that `timber status --page` in a checkout of the producer
starts it. Either fails the check, which exits 1.

- Not taken: pass a pin it cannot judge, as a scan reports it unknown.
  A gate that passes what it cannot see lets through the pin the
  invariant breaks.

### D2. A dependency no entry names is asked nothing, and an unread declaration in the scope fails

The check asks about no dependency whose identity no `[[timber]]` or
`[[git]]` entry names, and counts those dependencies as having no
dependency channel.

A declaration that could not be read is in the check's scope where it
may hold a pin that the check judges
(`a-gate-check-fails-what-it-cannot-read@8591711fbf84`: "A thing is in
its scope where it may hold what the check judges"). Each description
gives the input of a declaration that it cannot read, where it read
one: its type and its address. A flake or devenv input gives the type
that its lock records, its original reference and its locked reference.
A Cargo git dependency on another host gives `git` and its URL. An npm
dependency or a Python requirement that names neither its registry nor
GitHub gives its address and the address's scheme. A mise tool that
headwater does not read gives its backend and the tool as written. An
address names the repository `<owner>/<repo>` as `github:<owner>/<repo>`,
or as two segments of its path that stand one after the other. The
path follows the address's first `:` and any authority, and its query,
its fragment and a `.git` suffix are cut.

- An unread declaration whose address names a repository that a
  `[[timber]]` or `[[git]]` entry names, outright or by a prefix, is in
  the scope. The check names it with its location, its description,
  why, its address and that repository, counts it as unread, and fails,
  exiting 1.
- An unread declaration that gives no address, or an address that does
  not parse, is in the scope too, since the check cannot show that it
  holds nothing there. The check names it, counts it, and fails. A file
  that does not parse is one of these, whatever its description.
- Every other unread declaration is outside the scope. The check lists
  it in the text and the JSON with its type and its address, as outside
  the scope, and it fails nothing. So a third party's tarball, as crew's
  `pendingyou` on npm's registry or `rex` on `pkgs.superlogical.com`,
  passes. A tool's archive on timber's registry, whose path names
  `boomdrivedev/<tool>`, fails where the binding names that repository.

- Not taken: refuse every dependency no entry names, since
  `dependency-channel` is broken by a producer that names no channel.
  headwater cannot tell a producer of the family from any third party's
  package, and the binding is where a consumer says which are.
- Not taken: scope an unread declaration by the Package URL types its
  description can declare, as `nix-flake` declares `github`. A flake
  input can be a GitHub repository, so every tarball input of a third
  party failed a binding of GitHub repositories, although none of them
  can hold a bound producer's pin. boomdrive-design ruled this scope
  wrong (batch 266): the scope is set by identity, not by the kind of
  package.
- Not taken: fail every unread declaration. The invariant leaves alone
  an input that is shown to hold nothing in the check's scope, and a
  third party's package that no binding names.
- Not taken: the first two segments of an address's path only. An
  archive on a registry has its owner and its repository deeper in its
  path.

### D3. A binding it cannot read refuses the check

Where `.config/headwater.toml` is refused, the check asks nothing, names
the refusal and exits 2, since it cannot know any pin's channel.

### Consequences

- Good: a gate that requires `headwater:check` passes only pins it saw
  held, and no declaration in its scope that it could not read.
- Good: a consumer's third-party packages cost the check nothing.
- Bad: the check needs the host's timber serving process for a timber
  channel, so it runs on the host and on no forge runner.
- Bad: a producer of the family that the binding leaves out is not held
  to any channel; the count of dependencies with no channel shows it.
- Bad: a consumer's gate goes red on a declaration that gives no
  address, as a mise tool written by its registry's short name, a
  `go.mod` that does not parse, or a `Dockerfile` image that names a
  build argument; the line names the location and why.
- Bad: two segments of an address's path that spell a bound repository
  by chance put a declaration in the scope; the line names the
  repository, and the false failure is on the gate's safe side.
