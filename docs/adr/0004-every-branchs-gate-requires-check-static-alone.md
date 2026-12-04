---
number: 4
title: Every branch's gate requires check-static alone, and no test runs in a gate
status: proposed
date: 2026-12-03
decision-makers:
- the user, 2026-12-03, through afterthought-design and boomdrive-design's ruling
- the fix main--the-gate-requires-check-static-alone's code stage
---

# Every branch's gate requires check-static alone, and no test runs in a gate

Status: proposed, until the user has seen it as a record. The ruling is
the user's; the choices below that it does not name are the code stage's
own, made on the rules written and cheap to change.

Deciders: the user, 2026-12-03, through afterthought-design and
boomdrive-design: "We still want Crew, Flume, and Sluice running but we
do not want the slow tests running anywhere." The ruling, for every
boomdrive kit: no test runs in any gate. Each kit tags exactly its
format, lint and typecheck tasks with the moon tag `check-static`, the
same name in every kit, and every branch policy in `.config/sluice.toml`
requires `"#check-static"` alone, for the projects a candidate affects.
No test task, no cargo, nix or site build, and no other layer is in any
gate. A flake evaluation stays only where it builds nothing. The tasks
themselves stay, for agents and people to run by hand. The fix's code
stage, on the rest.

## Context and problem statement

Record 0001 had sluice require `check-fast` on `main` and on every bolt.
That layer runs each crate's tests, the site's build, and the root's
toolchain, versions and release checks on every candidate.

## Considered options

For the site's type check, `astro check`, which runs after `site:install`
fetches `bun.lock`'s packages:

1. Tag it `check-static`: it type-checks and builds nothing, and the
   install fetches packages and builds nothing either.
2. Leave it out of the gate, since it reaches the registry.

For the root's `toolchain`, `versions` and `release`:

1. Leave them out of the gate: none is a format, lint or type check.
2. Tag them `check-static`, since none runs a cargo test.

## Decision outcome

`bolt/*` and `main` each require `"#check-static"` alone. These eighteen
tasks carry the tag, beside `check-fast`: `format`, `lint` and
`typecheck` of `core`, `lookups`, `cli` and `plugin-boomdrive`;
`nix:lint` and `nix:typecheck`, which parses `flake.nix` and reads
`flake.lock` and evaluates nothing; `site:format`, `site:lint` and
`site:typecheck`; and `root:format`. The site's type check is option 1,
and the root's other checks option 1. sluice's moon runner already runs
only the required tasks that a candidate affects, so the policy names no
projects.

This replaces record 0001's gate, which required `check-fast`. Record
0001's other choices hold.

### Consequences

- No gate runs a test, the site's build, `root:toolchain`,
  `root:versions` or `root:release`. Agents and people run them by hand,
  with `devenv shell -- moon run ':#check-fast'` or one task, for each
  project that they change.
- The fast job of `.github/workflows/ci.yml` still runs `check-fast` on
  GitHub: the ruling changes only what sluice requires.
- headwater's gate departs from
  `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`,
  which has a bolt's gate run the unit and seam tiers and main's add the
  binary tier, and from `tools-at-their-pinned-versions@274efe1244ff` in
  that `root:toolchain` runs in no gate. The user's word of 2026-12-03 is
  newer than both; the claims are the design's to revise.
- A new project's format, lint and type check carry `check-static` as
  well as `check-fast` (`openspec/config.yaml`).
