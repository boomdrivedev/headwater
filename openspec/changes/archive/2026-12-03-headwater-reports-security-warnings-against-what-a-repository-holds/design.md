## Context

A scan reads the repository state once, asks each dependency's release
lookup in `headwater::scan::ask`, and derives the report in
`headwater_core::report::derive`, which reaches no lookup (32, 33). The
report gives every dependency `advisories: {status: "unread", reason: "no
advisory lookup is bound"}` and every release the fact `advisories:
"unread"`. The lookups crate reaches GitHub through the `gh` program and
timber over plain HTTP on the host. Nothing in the workspace speaks HTTPS.

See proposal.md for why; the requirements are the specs of this change.

## Goals / Non-Goals

**Goals:**

- One advisory lookup, OSV, behind a seam of its own (B.5), tested
  against recorded answers, with no test reaching the network.
- Every way a dependency's advisories can fail to be read is reported as
  such, never as not affected (18).

**Non-Goals:**

- Computing a score, ranking advisories or reading what they say (11).
- Any advisory lookup but OSV, and any cache of OSV's answers between
  scans: the held state is a later change (64).

## Decisions

### D1. The advisory lookup is a seam of its own

`headwater_core::seams` gains, beside `ReleaseLookup`:

```rust
pub struct AdvisoryQuery { pub identity: Identity, pub version: String }
pub enum Advisories { Read(Vec<Advisory>), Unreached(String) }
pub struct Advisory {
    pub id: String,
    pub aliases: Vec<String>,
    pub summary: Option<String>,
    pub severity: Vec<Severity>,          // OSV's entries: type and score
    pub database_severity: Option<String>, // database_specific.severity
    pub withdrawn: Option<String>,         // RFC 3339, where withdrawn
    pub link: String,
}
pub trait AdvisoryLookup {
    fn name(&self) -> &str;
    fn knows(&self, identity: &Identity) -> bool;
    fn read_advisories(&self, queries: &[AdvisoryQuery]) -> Vec<(AdvisoryQuery, Advisories)>;
}
```

`knows` is how the binding finds the profiles that recognise a
declaration (51). Folding advisories into `ReleaseLookup` was the other
way: it would make OSV a release lookup that lists no release, and B.3
and B.5 are separate contracts.

### D2. The derivation takes the advisory answers

`derive(reading, answers, advisories, options)`, where `advisories` is
`BTreeMap<Identity, Vec<AdvisoryAnswered>>` and `AdvisoryAnswered` is
`{ lookup, version, answer: Advisories }`. A caller that asks no advisory
lookup passes an empty map, and every dependency's advisories are then
known to no lookup. Bundling both maps into one `Answers` value was the
other way; it changes every caller as much and gains nothing until a
third kind of answer exists.

### D3. The report's advisories form

Each dependency's `advisories` keeps its `status` and `reason` and gains
fields (35):

```json
"advisories": {
  "status": "read",
  "affected": true,
  "lookups": [{ "lookup": "osv", "answer": "read", "versions": ["4.17.20", "4.17.21"] }],
  "named": [{
    "advisory": "GHSA-35jh-r3h4-6jhm",
    "aliases": ["CVE-2021-23337"],
    "summary": "Command Injection in lodash",
    "severity": [],
    "database_severity": "HIGH",
    "withdrawn": null,
    "link": "https://osv.dev/vulnerability/GHSA-35jh-r3h4-6jhm",
    "lookup": "osv",
    "pins": ["4.17.20"]
  }]
}
```

`status` is `read`, `unread` (with `reason`, each unreached lookup as
`<lookup>: <why>`), `known_to_no_lookup` or `pin_unknown`; `affected` is
given only where `status` is `read`. `named` holds each advisory once per
lookup, ordered by its identity, with the dependency's pins it names in
version order. The binding's `advisory_lookups` names each lookup that
answered for at least one identity, as `release_lookups` already does.

### D4. A dependency is unread when any lookup asked did not answer

The dependency's `status` is computed from its release and advisory
answers together, as the vocabulary's *unread* reads: unread where any
was unreached, naming each; else known to no lookup where no release
lookup was asked; else read. `newer` stays null only where the pin is
unknown or no release lookup listed it, so an OSV failure never hides a
release. Keeping `status` for release lookups alone was the other way;
it would report a dependency read whose advisories nobody could read,
and leave nothing to keep its tier due once the held state exists (16).

### D5. The advisories fact is never an empty list

weir refuses a fact with a list of no values. The fact is the advisories'
identities, a non-empty list; or one of the words `none`, `unread`,
`known to no lookup` and `pin unknown`, so a recorder's rule can match
each case (71).

### D6. OSV over HTTPS through ureq on rustls

`headwater_lookups::osv` reaches `https://api.osv.dev` through `ureq` 3,
default features off and `rustls` on, as sluice reaches its container
engine: blocking, one agent per scan, thirty seconds a request, the
User-Agent `headwater`, and no credential (38). The transport is a trait,

```rust
pub trait OsvApi {
    fn post(&self, path: &str, body: &Value) -> Result<Value, String>;
    fn get(&self, path: &str) -> Result<Value, String>;
}
```

and `Osv<A: OsvApi>` implements `AdvisoryLookup` over it, with
`OsvHttps` as the real transport and recorded answers in
`crates/headwater-lookups/tests/answers/osv-*.json` for the tests, as
GitHub's lookup is generic over `GraphQl`. Two other ways were weighed:
`curl` run as a program, as `gh` is, which would make the static binary
lean on a second host program for a lookup that needs no sign-in; and
`reqwest`, which brings an async runtime for a few blocking requests.
The record `docs/adr/0002-headwater-reaches-osv-over-https-through-ureq-on-rustls.md`
keeps this decision.

### D7. OSV knows the Package URL types it matches versions in

`Osv::knows` is true for `npm`, `pypi`, `cargo`, `golang`, `maven`,
`nuget` and `gem`. OSV answers a query for any other type with no
advisory, which would read as not affected. Asked on 2026-12-03 about
`pkg:github/tj-actions/changed-files` at 45.0.7, by Package URL and by
the `GitHub Actions` ecosystem, OSV gave nothing, though
GHSA-mrrh-fwg8-r2c3 names every version before 46.0.1: OSV does not
match versions in that ecosystem. So every `pkg:github` identity, each
flake input among them, is known to no advisory lookup (18). Asking OSV
about every identity was the other way, and the report would have said
not affected where nobody can tell.

### D8. A batched query, then each advisory once

OSV's `POST /v1/querybatch` takes up to a thousand queries and answers
each with the advisories' identities and a `next_page_token` where more
follow; a query with a token is asked again alone with `page_token`, to
thirty pages. It gives no severity, so each distinct identity it names is
read once per scan at `GET /v1/vulns/<id>`. The lookup reads them in
order, one at a time. A query whose advisory cannot be read is
unreached, naming it, since read-advisories answers whole or unreached
(47).

### D9. What the scan asks

`headwater::scan::ask_advisories(reading, lookups)` asks each advisory
lookup the binding binds (`Config::binds_advisory_lookup`) that `knows`
a dependency's identity about each distinct known pin of the
dependency's declarations, for every dependency of the reading, unplaced
ones among them (18, 59). `scan` derives from both answers. `Lookups`
gains `osv: O` where `O: OsvApi`, defaulting to `OsvHttps`.

### D10. A withdrawn advisory is given and affects nothing

An advisory is a warning that names versions as unsafe; a withdrawn one
no longer does. It stays in `named` with its `withdrawn` time, so nothing
OSV gave is hidden, and is left out of `affected` and the fact. Leaving
it out of the report altogether was the other way, and would hide what
the lookup answered (39).

### D11. The text for a person

Under each dependency, after its releases: for each advisory not
withdrawn, `advisory <id> (<aliases>) <database severity> names <pins>
<link>`, then its summary on the next line; or `advisories unread:
<reason>`. Nothing is printed for advisories read and naming no pin,
known to no lookup or of unknown pin, as the text already says nothing
of a dependency's lookups beyond its state.

## Risks / Trade-offs

- [A repository with many affected dependencies makes one request per
  distinct advisory each scan] → each advisory is read once a scan;
  keeping OSV's answers between scans waits on the held state (64).
- [OSV rate-limits or is down] → every query of the request is
  unreached with the reason, and each dependency it knows is unread,
  never not affected (18).
- [Until `headwater-reads-every-ecosystems-dependencies` lands, no
  identity a flake declares is one OSV knows] → the report says so for
  each, known to no lookup; the tests drive OSV through readings built
  with npm, PyPI and Cargo identities.
- [`ureq` and rustls add crates to `Cargo.lock`, which the flake's
  package builds from, and the gate's sandbox holds no network] → the
  lookups crate's type check, run in the devenv shell, fetches them into
  the host's Cargo cache before the gate runs; CI's build of the flake's
  package builds them for each platform.

## Migration Plan

The JSON form gains fields; no field is taken away. A program that read
`advisories.status` as always `unread`, or the fact `advisories` as
always `unread`, now meets the other values the specs name. Rollback is
reverting the change's commits.

## Open Questions

- Whether OSV matches a Go module's version spelled without its leading
  `v`: the lookup sends the pin as the Go description spells it, and the
  answer is found once that description lands.
- Clause 58 says of a release lookup what this change does for an
  advisory lookup, an identity no bound lookup knows reported as known to
  no lookup. Whether the statement says the same of advisory lookups in
  A.4 is the statement's to settle; the report already follows its
  vocabulary's *report*, "known to no lookup".
