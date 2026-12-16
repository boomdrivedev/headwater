---
number: 12
title: The check fails a pin it cannot show held, and asks nothing of an unbound one
status: proposed
date: 2026-12-16
decision-makers:
- the change each-pin-is-held-to-its-dependency-channel's design
- its apply stage, which wrote it into `headwater_core::check` and `headwater check`
- the change headwaters-pin-check-fails-a-declaration-it-cannot-read's design (D1, D2), for the scope of D2's unread declaration
---

# The check fails a pin it cannot show held, and asks nothing of an unbound one

Status: proposed, until the user has seen it as a record. That each pin
on a consumer's main is an artifact its dependency channel has held is
the accepted invariant `each-pin-on-main-is-on-its-dependency-channel`;
that a check a gate requires fails each thing in its scope that it
cannot read is the accepted invariant
`a-gate-check-fails-what-it-cannot-read@8591711fbf84`. What
`headwater check` does with a pin it cannot judge, with a dependency no
entry names, and which unread declarations are in its scope, is the
designs' own (each-pin-is-held-to-its-dependency-channel D4;
headwaters-pin-check-fails-a-declaration-it-cannot-read D1, D2), made
on the rules written, so cheap to change. The Boom decision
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
which may hold the pin of a producer the binding names.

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

A declaration that could not be read is in the check's scope where its
dependency description can declare a dependency that the binding names
(`a-gate-check-fails-what-it-cannot-read@8591711fbf84`). Each
description states the Package URL types of the identities it can
declare: `nix-flake` and `devenv` `github`; `github-actions` `github`
and `docker`; `cargo` `cargo` and `github`; `npm` `npm` and `github`;
`python` `pypi` and `github`; `go` `golang`; `mise` `github`, `cargo`,
`npm`, `pypi` and `golang`; `container-images` `docker`; and
`watch-list` every type. The binding names a type where a `[[timber]]`
or `[[git]]` entry names an identity of it, or gives a prefix `p` where
`pkg:<type>/` begins with `p` or `p` begins with `pkg:<type>/`; for
every type, any entry. A declaration in the scope is unread: the check
names it with its location, its description and why, counts it, and
fails, exiting 1. One of no description fails too, since the check
cannot show it outside its scope. Any other is named in the text and
the JSON with that it can declare no dependency the binding names, and
fails nothing.

- Not taken: refuse every dependency no entry names, since
  `dependency-channel` is broken by a producer that names no channel.
  headwater cannot tell a producer of the family from any third party's
  package, and the binding is where a consumer says which are.
- Not taken: narrow an unread declaration by what it says, as a flake
  input of type `path` or a `Dockerfile` argument. The description could
  not read it, so what it holds is not known; reading it twice makes a
  second reader of every description.
- Not taken: fail every unread declaration. A `Dockerfile` that names a
  build argument can hold no GitHub repository's pin, and the invariant
  leaves an input outside the check's scope alone.
- Not taken: the identities each description can declare, not their
  types. An unread declaration gives no identity, and an entry's prefix
  is spelt by type first.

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
- Bad: a consumer's gate goes red on a declaration in its scope that it
  never saw unread, as a mise tool written by its registry's short name
  where the binding names GitHub repositories; the line names the
  location and why.
