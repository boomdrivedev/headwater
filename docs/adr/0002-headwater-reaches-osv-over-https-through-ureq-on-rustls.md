---
number: 2
title: headwater reaches OSV over HTTPS through ureq on rustls
status: proposed
date: 2026-12-03
decision-makers:
- the design of the change headwater-reports-security-warnings-against-what-a-repository-holds
- that change's code stage
---

# headwater reaches OSV over HTTPS through ureq on rustls

Status: proposed, until the user has seen it as a record. The choice is
the change's design's own (its decision D6), made on the rules written
and cheap to change: the transport is a trait, and one type implements
it.

Deciders: the design of the change
`headwater-reports-security-warnings-against-what-a-repository-holds`,
and its code stage, which built it.

Sources: boomdrivedev/blueprints `design/headwater/requirements.md`
C.5, 37, 38 and 47; the change's `design.md`, D6 and D8.

## Context and problem statement

The advisory lookup the statement names, OSV (C.5), answers over HTTPS
at `https://api.osv.dev`: a batched query, `POST /v1/querybatch`, and
each advisory at `GET /v1/vulns/<id>`. It needs no sign-in (38). Until
this change nothing in headwater spoke HTTPS: the GitHub lookup runs the
asker's `gh`, which signs in as them, and the timber lookup speaks plain
HTTP to the serving process on the host. headwater ships as one static
binary for each platform, built by the flake.

## Considered options

1. `curl`, run as a program, as `gh` is run for GitHub.
2. `reqwest`, the usual Rust HTTP client.
3. `ureq` 3, default features off and `rustls` on: a blocking client
   that carries its own TLS and its own roots.

## Decision outcome

Option 3. `headwater_lookups::osv::OsvHttps` reaches OSV through one
`ureq` agent a scan, thirty seconds a request, the User-Agent
`headwater` and no credential, as sluice reaches its container engine.
It is the real transport of the trait `OsvApi`, over which `Osv`
implements the core's `AdvisoryLookup`; the tests answer from OSV's
recorded answers through the same trait, as GitHub's lookup is generic
over `GraphQl`.

Option 1 would make the static binary lean on a second host program for
a lookup that needs no sign-in, and its errors would come back as a
program's exit and its standard error. Option 2 brings an async runtime
for a few blocking requests a scan.

### Consequences

- `Cargo.lock` gains `ureq`, `rustls`, `ring` and `webpki-roots`, with
  what they bring; the flake's package builds them for each platform,
  and `ring` builds with the C compiler the build already has.
- The roots are `webpki-roots`' own, so a scan trusts the same
  authorities on every host and reads no host's certificate store.
- A scan of a repository that declares a dependency OSV knows reaches
  `api.osv.dev`; one that declares none never does.
- When plan step H2 writes headwater's rules, the rule for what a lookup
  sends beyond the host cites this record.
