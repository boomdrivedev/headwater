## Why

headwater reports every dependency's advisories as unread: no advisory
lookup is bound, so a repository that runs a version an advisory names as
unsafe is never told (18). This change binds the advisory lookup the
statement names, OSV (C.5), so every scan reads the advisories of every
known pin a repository holds (59) and reports each dependency an advisory
names as affected, apart from upstream's notes (19).

## What Changes

- **The advisory lookup's seam.** read-advisories (47) as a trait of the
  core beside the release lookup's: given identities and versions, every
  advisory naming each version, with its identity, its severity as the
  advisory gives it and a link, or that the lookup could not be reached.
- **The OSV advisory lookup (C.5).** OSV's batched query by Package URL
  and version, a thousand queries a request, each page followed, then
  each advisory it names read once for its severity and aliases. It
  answers for the Package URL types whose versions OSV matches: npm,
  PyPI, Cargo, Go, Maven, NuGet and RubyGems. It sends nothing of the
  repository but the identities and versions asked (37) and no
  credential (38).
- **Advisories in the report.** Each dependency is reported affected
  where an advisory names any of its declarations' pins, naming each
  advisory and the pins it names (18). Its advisories are unread where
  the lookup was not reached, known to no lookup where no bound advisory
  lookup knows its identity, and of unknown pin where no declaration
  gives one: never not affected (18). A dependency whose advisory lookup
  did not answer is unread, and its newer releases are still reported
  (16). Each release's facts name the advisories naming its dependency's
  pins (71).
- **The binding.** `[binding] advisory_lookups` in
  `.config/headwater.toml` names the advisory lookups bound; left out, it
  binds every advisory lookup that knows one of the repository's
  identities (51, 67, C.7).
- **The scan and its surfaces.** `headwater scan` asks the advisory
  lookup about every known pin, whichever tiers it covers (59); its text
  gives each advisory beside the dependency it names, and its JSON gains
  the advisories' fields (35). `headwater capture` carries the advisories
  in each release's facts and names a dependency whose advisories are
  unread in its completion.

Out of scope, each waiting on a later change:

- A brief's advisories, every advisory naming the release it moves to
  (25, 26), wait on briefs, plan step H4.
- An acknowledgement that leaves an affected dependency affected (22,
  S10) waits on acknowledgements and the store, plan step H4.
- Keeping the advisory lookup's last answer beside a failure (64), and a
  tier left due by an advisory lookup that did not answer (16, complete),
  wait on the held state, plan step H4.
- The dependency descriptions whose identities OSV answers for (npm,
  Python, Cargo, Go) come with the change
  `headwater-reads-every-ecosystems-dependencies`. Until it lands, the
  Nix flake is the one description, and OSV knows none of its
  `pkg:github` identities: each flake input's advisories are known to no
  lookup.
- A capture of an advisory that names a pin with no newer release: the
  adapter prints captures of releases (section 9).

## Capabilities

### New Capabilities

- `osv-advisory-lookup`: the OSV advisory lookup (C.5), which identities
  it answers for, its batched queries, each advisory read whole, and when
  it is unreached.

### Modified Capabilities

- `scan-report`: each dependency's advisories replace "advisories are
  unread": affected and the advisories naming its pins, or why they could
  not be read; a dependency is unread where its advisory lookup did not
  answer; each release's facts name the advisories.
- `tiers-declaration`: the binding names the advisory lookups.
- `command-line`: the scan asks the advisory lookup about every known
  pin, and the text gives each advisory.
- `release-captures`: the facts carry the advisories, and the completion
  names a dependency whose advisories are unread.

## Impact

- `crates/headwater-core`: the seam (`seams.rs`), the binding
  (`config.rs`) and the derivation (`report.rs`), whose `derive` takes
  the advisory lookups' answers.
- `crates/headwater-lookups`: the OSV lookup, `osv.rs`, over HTTPS
  through `ureq` on rustls, a new dependency in `Cargo.toml` and
  `Cargo.lock`.
- `crates/headwater`: the scan asks OSV, and the text gives advisories.
- `plugins/boomdrive`: the facts and the completion.
- The site's how-it-works page, the README and CLAUDE.md, and a record
  in `docs/adr/` for how headwater reaches OSV.
- The network: a scan of a repository that declares an npm, PyPI, Cargo,
  Go, Maven, NuGet or RubyGems dependency now reaches `api.osv.dev`.
