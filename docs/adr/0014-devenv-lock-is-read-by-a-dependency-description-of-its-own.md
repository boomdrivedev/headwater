---
number: 14
title: devenv.lock is read by a dependency description of its own
status: proposed
date: 2026-12-13
decision-makers:
- the change a-branch-pin-moves-only-to-its-branchs-head's design
- its apply stage, which wrote it into `headwater_core::flake` and `headwater_core::devenv`
---

# devenv.lock is read by a dependency description of its own

Status: proposed, until the user has seen it as a record. That a
consumer's pin of a producer is held to its dependency channel is the
accepted decision
`dependency-channels-are-named-in-headwater-and-checked-in-the-merge-gate`;
that headwater reads `devenv.lock` through a description of its own is
the change's design's own (D4, D6), made on the rules written, so cheap
to change. It is proposed to Boom as the decision
`devenv-lock-is-read-by-a-dependency-description-of-its-own`.

## Context and problem statement

A consumer pins a git branch of a producer in `devenv.yaml` and
`devenv.lock`: weir pins boomdrivedev/schemas at one commit of its
`stable` branch there. headwater read `flake.lock` and no
`devenv.lock`, so `headwater check` never saw the schema sets' pins,
and no capture or bump could reach them. `devenv.lock` has
`flake.lock`'s form, and `devenv.yaml` gives each input's URL on a
line, as `url: github:boomdrivedev/schemas/3713d313…`.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. A description of its own, over the flake's reading

`headwater_core::flake` is the reading and moves of a Nix lock, given
its lock, the file its claims are lines of, its profile and its lock
command. The profile `nix-flake` reads `flake.lock` with claims in
`flake.nix`, and locks with `nix flake lock`. The profile `devenv`
(`headwater_core::devenv`) reads `devenv.lock` with claims in
`devenv.yaml`, and locks one input with `devenv update <input>`. A
binding names it `devenv`, and with no binding it binds where the
checkout tracks `devenv.lock`. A reading names it after `nix-flake`.

- Not taken: read `devenv.lock` under `nix-flake`. A binding names
  each kind of file by its description, and the two lock their inputs
  by different commands.
- Not taken: evaluate `devenv.yaml`. A description reads its lock
  alone and evaluates no Nix.

### Consequences

- Good: the check holds each pin that `devenv.lock` records to its
  dependency channel, the schema sets' pins among them.
- Good: the flake and devenv descriptions share one reading and one
  move, so the two never spell one input two ways.
- Bad: headwater's own checkout, which tracks `devenv.lock`, now
  reports its devenv inputs as dependencies.
