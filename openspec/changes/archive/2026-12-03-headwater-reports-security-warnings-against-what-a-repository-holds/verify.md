# Verify: headwater-reports-security-warnings-against-what-a-repository-holds

The report on this change as the branch
`change/headwater-reports-security-warnings-against-what-a-repository-holds`
holds it at 082b58c, cut from `bolt/headwater-reads-and-reports-every-ecosystem`.
The whole checks pass, every task is done, the change validates strictly,
and every requirement and scenario of its five specs is met by the work.

## The whole checks

`devenv shell -- moon run ':#check-fast'`, the layer `.config/sluice.toml`
requires of `main` and every bolt, run once at 082b58c on 2026-12-03:
exit 0, 27 tasks completed (3 cached: `nix:lint`, `nix:typecheck`,
`site:build`), none failed.

| project | tasks |
|---|---|
| `core` | format, lint, typecheck, test |
| `lookups` | format, lint, typecheck, test |
| `cli` | format, lint, typecheck, test |
| `plugin-boomdrive` | format, lint, typecheck, test |
| `nix` | lint, typecheck |
| `site` | install, format, lint, typecheck, build |
| `root` | format, toolchain, versions, release |

The tests that ran, every one passing:

| project | suite | passed |
|---|---|---|
| `core` | unit tests | 21 |
| `core` | `tests/reading.rs` | 2 |
| `core` | `tests/report.rs` | 17 |
| `lookups` | `tests/lookups.rs` | 14 |
| `cli` | `tests/scan.rs` | 7 |
| `plugin-boomdrive` | `tests/capture.rs` | 5 |

Each test a task names ran by its name and passed: `c7_the_binding_names_the_advisory_lookups`;
the six `eighteen_` tests and `nineteen_advisories_stand_apart_from_notes`,
`seventy_one_facts_name_the_advisories` and `seventy_one_facts_and_ten_identity`
in `core`; the three `c5_osv_queries_`, three `c5_osv_reads_`,
`c5_osv_knows_the_types_whose_versions_it_matches` and the two
`forty_seven_osv_unreached_` tests in `lookups`;
`fifty_nine_every_known_pin_is_asked_of_osv`,
`fifty_one_the_binding_names_its_advisory_lookups` and
`thirty_five_the_text_gives_each_advisory` in `cli`; and
`seventy_one_a_captures_facts_name_its_advisories` and
`eighteen_an_unreached_advisory_lookup_fails_its_dependency_and_keeps_its_captures`
in `plugin-boomdrive`.

## OpenSpec

- `devenv shell -- openspec instructions apply --change headwater-reports-security-warnings-against-what-a-repository-holds --json`:
  state `all_done`, 21 of 21 tasks complete, none remaining.
- `devenv shell -- openspec validate headwater-reports-security-warnings-against-what-a-repository-holds --strict`:
  `Change 'headwater-reports-security-warnings-against-what-a-repository-holds' is valid`, exit 0.

## Each spec against the work

### `osv-advisory-lookup` (added)

- **The identities OSV answers for.** `Osv::knows`
  (`crates/headwater-lookups/src/osv.rs:128`) is true for `KNOWN_TYPES`,
  the seven types, and no other; `c5_osv_knows_the_types_whose_versions_it_matches`
  holds `pkg:npm/lodash` known and `pkg:github/boomdrivedev/sluice` not.
- **A thousand queries a request.** `read_advisories` asks the first page
  of every query in chunks of `BATCH` (1000) (`osv.rs:144`); `ask`
  (`osv.rs:202`) names only the Package URL, as `Identity`'s display
  gives it without a version, and the version. `OsvHttps` sends the
  User-Agent `headwater` and no credential. `c5_osv_queries_a_thousand_a_request`
  holds two requests of 1000 and 1 for 1001 queries, each read with no
  advisory; `c5_osv_queries_name_only_identities_and_versions` holds the
  body byte for byte as the scenario gives it.
- **Every page of a query.** A query answered with `next_page_token` is
  asked again alone with `page_token` until none is given, and is
  unreached, saying so, past `MOST_PAGES` (30) (`osv.rs:150`);
  `c5_osv_queries_follow_each_page_token` holds both pages' advisories
  read as the one query's. The thirty-page limit is read from the code;
  no scenario or test reaches it.
- **Each advisory read whole.** Each distinct identity the queries name is
  read once at `GET /v1/vulns/<id>` (`osv.rs:265`), with its aliases,
  summary, severity entries' type and score as given,
  `database_specific.severity`, withdrawn time and the link
  `https://osv.dev/vulnerability/<id>`; nothing is computed.
  `c5_osv_reads_each_advisory_once` (GHSA-35jh-r3h4-6jhm for 4.17.19 and
  4.17.20, read once, with CVE-2021-23337, its summary and `HIGH`) and
  `c5_osv_reads_a_cvss_vector_as_given` (RUSTSEC-2020-0071's `CVSS_V3`
  vector as given) hold the three scenarios.
- **A version no advisory names.** A result with no `vulns` reads as
  `Advisories::Read(vec![])`; `c5_osv_reads_no_advisory_as_none`.
- **An unreached lookup says why.** `OsvHttps` answers a status that is
  not success as `HTTP <code>` (`osv.rs:66`), with a thirty-second
  `timeout_global`; a request failing or not reading leaves every query
  of it unreached with the reason, and a query whose advisory cannot be
  read is unreached naming it (`osv.rs:187`). `forty_seven_osv_unreached_by_http_503`
  and `forty_seven_osv_unreached_by_an_advisory_that_cannot_be_read`
  hold both scenarios, the other query read with RUSTSEC-2020-0071.

### `tiers-declaration` (added)

- **The binding names the advisory lookups.** `Binding::advisory_lookups`
  and `Config::binds_advisory_lookup` (`crates/headwater-core/src/config.rs:251`):
  absent binds every advisory lookup, `[]` binds none;
  `c7_the_binding_names_the_advisory_lookups` holds both scenarios.

### `command-line` (added)

- **The scan asks about every known pin.** `ask_advisories`
  (`crates/headwater/src/scan.rs:77`) asks each bound lookup that `knows`
  an identity about each distinct `Pin::Known` of its declarations, for
  every dependency of the reading, unplaced ones among them, and about no
  unknown pin; it sends no request where it has no query.
  `fifty_nine_every_known_pin_is_asked_of_osv` holds both scenarios: OSV
  asked about lodash at 4.17.20 and 4.17.21 alone, and the unplaced lodash
  carrying its advisories.
- **Advisories in the text for a person.** `advisories_text`
  (`crates/headwater/src/render.rs:86`) gives each advisory not withdrawn
  with its identity, aliases, database severity, pins, link and summary,
  and `advisories unread: <reason>`; `thirty_five_the_text_gives_each_advisory`
  holds both scenarios.

### `scan-report` (added, modified, removed)

- **An advisory naming a pin makes its dependency affected.**
  `advisories_report` (`crates/headwater-core/src/report.rs:457`) gives
  each advisory once per lookup with the pins it names in version order,
  and reads `affected` only where every answering lookup read each known
  pin; `eighteen_affected_by_an_advisory_naming_one_of_two_pins` and
  `eighteen_affected_by_none_where_no_advisory_names_a_pin`.
- **A withdrawn advisory affects nothing.** It stays in `named` with its
  `withdrawn`, and is left out of `affected` and the fact;
  `eighteen_withdrawn_advisory_affects_nothing`.
- **Advisories that could not be read are never none.** `unread` naming
  `<lookup>: <why>`, `known_to_no_lookup` and `pin_unknown` carry no
  `affected`; `eighteen_never_none_when_osv_is_unreached`,
  `eighteen_never_none_for_an_identity_no_advisory_lookup_knows` and
  `eighteen_never_none_for_an_unknown_pin`. A dependency with no known
  pin reads `pin_unknown` whether or not a lookup knows its identity
  (`report.rs:534`); either word says neither affected nor not, as the
  requirement asks.
- **Advisories stand apart from notes.** The derivation reads no advisory
  from notes nor folds one into them; `nineteen_advisories_stand_apart_from_notes`.
- **The advisories fact.** `advisories_fact` (`report.rs:558`) gives the
  identities not withdrawn, else `none`, `unread`, `known to no lookup` or
  `pin unknown`, never an empty list; `seventy_one_facts_name_the_advisories`.
- **The report names the advisory lookups it asked.** The binding's
  `advisory_lookups` (`report.rs:308`) names each lookup with an answer
  for at least one identity, and `ask_advisories` records none for a
  lookup asked nothing; `eighteen_affected_by_none_where_no_advisory_names_a_pin`
  (a flake's `pkg:github` dependency, none named) and
  `eighteen_affected_by_an_advisory_naming_one_of_two_pins` (`osv`).
- **Each dependency says how it was read (modified).** The status is
  unread where any release or advisory lookup asked was unreached, naming
  each (`report.rs:362`); `newer` stays null only where the pin is
  unknown or no release lookup listed it (`report.rs:444`).
  `eighteen_never_none_when_osv_is_unreached` holds lodash unread naming
  `osv: HTTP 503` with 4.17.21 among its newer releases; the two earlier
  scenarios hold through `s3_an_unreached_lookup_is_unread_with_its_reason`
  and `three_unknown_pins_and_fifty_eight_unknown_identities`.
- **A release's identity and its facts (modified).** Each release's facts
  carry `advisories` from its dependency; `seventy_one_facts_and_ten_identity`
  expects `known to no lookup` for `pkg:github/acme/ui@1.0.1`.
- **Advisories are unread (removed).** No dependency is given the fixed
  `no advisory lookup is bound` any longer: `AdvisoriesReport` takes its
  status from the advisory answers.

### `release-captures` (modified)

- **The facts travel in the offer.** The adapter carries the report's
  facts unchanged; `seventy_one_a_captures_facts_name_its_advisories`
  holds `["GHSA-35jh-r3h4-6jhm"]` and `none`, each passing weir's pack,
  and `c12_one_capture_per_newer_release_passes_the_pack` the level and
  identity.
- **The completion names what could not be listed.** The adapter fails
  each unread dependency with its status's reason
  (`plugins/boomdrive/src/lib.rs:96`), which now names an unreached
  advisory lookup; `eighteen_an_unreached_advisory_lookup_fails_its_dependency_and_keeps_its_captures`
  holds lodash 4.17.21 captured with `unread` and `pkg:npm/lodash`
  failed naming `osv: HTTP 503`. The tarball checkout still reaches no
  network: it holds no identity OSV knows, so OSV is asked nothing
  (`c1_the_binarys_capture_passes_the_pack`).

## Notes

- A severity entry OSV gives without a `type` or a `score` is left out
  (`osv.rs`, `advisory`); OSV's schema requires both, so none is expected.
- The ADR `docs/adr/0002-headwater-reaches-osv-over-https-through-ureq-on-rustls.md`
  stands proposed, as task 3.6 asks, until the person's yes.
