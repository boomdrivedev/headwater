---
number: 12
title: The check fails a pin it cannot show held, and asks nothing of an unbound one
status: proposed
date: 2026-12-12
decision-makers:
- the change each-pin-is-held-to-its-dependency-channel's design
- its apply stage, which wrote it into `headwater_core::check` and `headwater check`
---

# The check fails a pin it cannot show held, and asks nothing of an unbound one

Status: proposed, until the user has seen it as a record. That each pin
on a consumer's main is an artifact its dependency channel has held is
the accepted invariant `each-pin-on-main-is-on-its-dependency-channel`;
what `headwater check` does with a pin it cannot judge, and with a
dependency no entry names, is the change's design's own (D4), made on
the rules written, so cheap to change. It is proposed to Boom as the
decision
`headwater-check-fails-a-pin-it-cannot-show-held-and-asks-nothing-of-an-unbound-one`.

## Context and problem statement

`headwater check` is a required check of a consumer's main gate. Some
pins give nothing a channel can be asked about: a pin of a timber
channel at a branch or a revision, whose version is unknown, and a pin
of a branch whose lock records no commit. Some channels cannot be asked:
no timber serving process answers, or `gh` is not signed in. And many of
a consumer's dependencies are third parties' packages, which no
`[[timber]]` or `[[git]]` entry names.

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

### D2. A dependency no entry names is asked nothing

The check asks about no dependency whose identity no `[[timber]]` or
`[[git]]` entry names, and counts those dependencies as having no
dependency channel. A declaration that could not be read is named in
the text and the JSON, and fails nothing.

- Not taken: refuse every dependency no entry names, since
  `dependency-channel` is broken by a producer that names no channel.
  headwater cannot tell a producer of the family from any third party's
  package, and the binding is where a consumer says which are.
- Not taken: fail on an unread declaration. A lockfile headwater cannot
  parse fails the consumer's own build first.

### D3. A binding it cannot read refuses the check

Where `.config/headwater.toml` is refused, the check asks nothing, names
the refusal and exits 2, since it cannot know any pin's channel.

### Consequences

- Good: a gate that requires `headwater:check` passes only pins it saw
  held.
- Good: a consumer's third-party packages cost the check nothing.
- Bad: the check needs the host's timber serving process for a timber
  channel, so it runs on the host and on no forge runner.
- Bad: a producer of the family that the binding leaves out is not held
  to any channel; the count of dependencies with no channel shows it.
