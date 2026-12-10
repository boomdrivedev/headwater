## Why

headwater keeps its held state in one clone's git directory, so a scan
on one host and a scan on another each start over, nothing a person
gives on a release is kept at all, and no reader but a checkout of the
clone can see what headwater found. The accepted decision
`headwater-keeps-its-held-state-as-its-store-for-each-drive@a06338c6caee`
moves the held state into headwater's store for the drive, and
headwater's statement now binds its store to it (C.6, amended in
boomdrivedev/blueprints at fd2ad9a). This change makes headwater
remember what it has seen of each repository of the drive between
scans: the releases it reported, the notes it read, and the
acknowledgements a person gives.

## What Changes

- **headwater's store for each drive (C.6, B.6).** headwater opens
  `headwater_<drive>` through weir-resident in `stores/` of its state
  folder, as every tool of the family opens its store
  (`a-tool-opens-its-store-for-a-drive-through-weir-resident`). Its
  events have one schema, `schema/v1/`, in weir's form, and the Rust of
  its events is what weir's generator writes from it. A command takes
  its drive from `--drive`, else `HEADWATER_DRIVE`, else `local`. The
  store syncs while an account's `host.toml` names the drive, and the
  drive `local` never syncs.
- **A repository of the drive.** The held state is kept for a
  repository of the drive, named by the owner and name of its clone's
  `origin` remote, so every checkout of it on every host of the drive
  reads one held state (28, 50, 61).
- **What a scan keeps (A.7).** Each run that scans a tier ends with one
  `Scanned` event: the repository, the tiers it covered and, for each
  dependency, its identity, its pin, each release lookup's answer of the
  releases at or newer than the pin with their levels or its failure,
  the advisories that name it, or that it is unread. The tables keep,
  for each identity and lookup, the later answer and the later failure
  (30, 63, 64). A kept answer stands for a dependency only while its pin
  is at or before the dependency's pin now; otherwise its tier is due.
- **The notes it read.** Notes are kept whole on the host, under
  headwater's data folder, by identity, release and notes lookup, and
  never in the store. A release a report holds whose notes this host has
  none of has them unread until its tier's next scan reads them (54,
  55).
- **Acknowledgements (A.5).** `headwater ack` gives one release of one
  dependency the word `dismissed`, `skipped` or `withdrawn`, naming who
  gives it, the asker's git identity by default, as one `Acknowledged`
  event (20, 24, 60). A report leaves out a dismissed release, and a
  skipped one until a newer release that is not withdrawn is listed
  (21); it still reports every advisory (22); `--disregard-acknowledgements`
  gives the report the pins alone decide (23); and every acknowledgement
  of a dependency stays readable in each report that holds it (24).
- **The store is opened for one read or one write.** A command opens
  the store to read it, shuts it while the lookups run, and opens it
  again to write one event at the version read, waiting up to 30 seconds
  for a store another command holds and, where the store syncs, up to 30
  seconds for its event to reach the cloud.
- **BREAKING:** the git directory is no longer a store. headwater
  neither reads nor writes `<git common dir>/headwater/`, and a scan
  after this change finds every tier due once. Nothing is carried over:
  everything the git directory held can be discarded (29), and it held
  no acknowledgement.

Out of scope, each waiting on a later change:

- The adapter reading every repository of the drive in one run and
  stating `pinned_by`
  (`a-releases-capture-names-each-repository-of-the-drive-that-pins-it`)
  waits on a later headwater change; a run still reads one checkout.
- The cloud speaking version 1 of headwater's schema, which a synced
  drive's events need before the cloud takes them
  (`each-tool-offers-only-schema-versions-the-cloud-speaks`), and the
  console's Dependencies page that reads the store, wait on a
  boomdrive-cloud change. Until then the drive `local` holds its events
  on the host, and a synced drive's events wait on the host's copy,
  shown as the cloud refuses them.
- A repository moved on GitHub keeping its held state under its earlier
  names waits on a later change that reads the earlier names `host.toml`
  gives; until then each record keeps the name it was written with.
- A serving process that leads headwater's stores waits on a later
  change, should commands that take turns at the store prove too slow;
  the events do not change with it.
- `overview`, `notes` and `brief`, and acknowledging through the Claude
  Code and herdr plugins, wait on plan steps H4 and H7.

## Capabilities

### New Capabilities

- `drive-store`: headwater's store for each drive: its schema and the
  Rust weir writes from it, the versions it speaks, the drive a command
  takes, its folder, its sync, how a command opens it for one read or
  one write, and how a repository of the drive is named.
- `acknowledgements`: `headwater ack`, the words it gives and who gives
  them, the latest deciding, what a report leaves out by them, the
  report that disregards them, and their staying readable.

### Modified Capabilities

- `held-state`: kept in headwater's store for the drive for a
  repository of the drive, not in the clone's git directory; a scan's
  findings as one event; a kept answer standing only for a pin at or
  after its own; the scans discardable apart from the acknowledgements;
  notes kept on the host; a held state unread where the store cannot be
  opened or the clone names no `origin`.
- `due-tiers`: a dependency whose kept answer is of a pin newer than its
  own counts as never scanned, so its tier is due.
- `scan-report`: the report names its drive, store and repository;
  leaves out acknowledged releases and gives each dependency's
  acknowledgements; marks notes this host does not keep as unread.
- `command-line`: `headwater scan` takes `--drive` and
  `--disregard-acknowledgements`; `headwater ack` gives an
  acknowledgement; the text names the held state's drive and store.
- `release-captures`: a run takes its drive from `--drive`, the
  configuration's `drive`, `HEADWATER_DRIVE` or `local`, and writes that
  drive's store; its captures leave out acknowledged releases as the
  report does.

## Impact

- A new crate, `crates/headwater-store` (moon project `store`): the
  generated events, the spoken versions, the opening, the tables and
  their materializers, the store's profile of the core's `Store` seam,
  and the host's notes folder. It takes `weir-resident`, `weir-schema`,
  `weir-instance` and `weir-attach` at one revision of weir, LiveStore's
  Rust crates at the source and revision weir names
  (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`),
  and tokio; the other weir crates move to the same revision.
- `schema/v1/`: `Scanned.schema.json`, `Acknowledged.schema.json` and
  `shared.schema.json`, formatted by treefmt's Biome.
- `crates/headwater-core`: the `Store` seam records events and its fake
  folds them; `held.rs` keeps the pin of each answer and the
  acknowledgements; `report.rs` applies acknowledgements; `store.rs`
  loses `GitDirectory`; the seam suite is shared with `headwater-store`.
- `crates/headwater`: `scan`, `capture` and the new `ack` open the
  drive's store; `render.rs` names the drive and gives acknowledgements.
- `plugins/boomdrive`: the configuration's schema gains `drive`.
- `flake.nix` and `devenv.nix`: bindgen's libclang from nixpkgs, as
  LiveStore's crates need.
- Docs: a record in `docs/adr/` superseding 0006, the README, CLAUDE.md,
  the site's how-it-works, design and roadmap pages, and Boom: the
  design's decisions proposed as claims, and headwater's store's
  narrative (`a-stores-narrative-draws-its-newest-schema-version`).
