---
number: 19
title: The capture adapter's configuration names the drive's checkouts
status: proposed
date: 2026-12-15
decision-makers:
- the change headwater-says-which-packages-a-repository-takes's design
- its apply stage, which wrote it into `headwater::capture` and the plugin's `config.schema.json`
---

# The capture adapter's configuration names the drive's checkouts

Status: proposed, until the user has seen it as a record. That
headwater's adapter prints one capture for each release, offered to each
repository of the drive that takes it, is the invariant
`a-releases-capture-names-each-repository-that-takes-it` (section 9).
Where a run finds the drive's checkouts is the change's design's own
(D3), made on the rules written, so cheap to change. It is proposed to
Boom as the decision
`the-capture-adapters-configuration-names-the-drives-checkouts`.

## Context and problem statement

`headwater capture` read one checkout: `--repo`, else the configuration's
`repository`, else the current directory. The claim has the adapter
read every repository of the drive in one run. A host keeps each
registered repository's names in `host.toml`'s `registered_repositories`,
but where its clone lies is the runner's own configuration, which no
claim gives to every tool, and weir's attachment crate at headwater's pin
refuses `repositories` in the host's own drives. The inbox's settings
already configure the adapter.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D3. The adapter's configuration names the drive's checkouts

`headwater capture` takes `--repo` many times. The checkouts read are
each `--repo`, else the configuration's `repositories`, else its
`repository`, else `.`. `headwater::capture` names each checkout's
repository with `headwater_core::reading::repository`. A checkout that
names none, or a second checkout of a repository already named, becomes
a failure of the completion, `what` its path and `why` the reason, and
is not scanned. Each named checkout is scanned with `scan::scan` against
one `DriveStore` of the run's drive, in the order given, as a scan of it
alone would be. The schema admits `repository` or `repositories`, a list
of at least one string, not both.

- Not taken: read `registered_repositories` and find each clone under
  the runner's `repository_root`. It reads another tool's file for a
  path no contract fixes, and leaves the host's own drives out.
- Not taken: scan each checkout the way it is given, a second of one
  repository among them. Two reports of one repository would offer one
  release to it twice and write its held state twice in one run.
- Not taken: read a checkout with no name with no held state, as a scan
  does. `offered_to` names a repository, and a checkout with no name has
  none to give.

### Consequences

- Good: one run reads the drive's repositories, and each keeps its held
  state as a scan of it alone keeps it.
- Bad: the inbox's keeper names each checkout; a checkout left out of the
  configuration is offered no release. Reading `host.toml` waits on a
  claim that says where a host's clone of each registered repository
  lies.
