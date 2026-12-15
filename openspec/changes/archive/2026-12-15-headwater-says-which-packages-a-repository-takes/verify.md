# Verify: headwater-says-which-packages-a-repository-takes

The verify stage's report on `change/headwater-says-which-packages-a-repository-takes`
at `49c5aa3`, cut from `bolt/headwater-says-which-packages-each-repository-takes`.

## Outcome

The checks pass and the work holds: every task is done, the change is
valid, and each requirement and scenario of its four delta specs is met by
code and a test that names it. The change is ready to archive.

## The checks

`sluice exec bolt/headwater-says-which-packages-each-repository-takes`, run
once with no command, ran the checks the head affects against the bolt:
21 tasks, every one passed, and sluice recorded 20 results under their keys
for `49c5aa3`.

| project | tasks |
|---|---|
| core | format, lint, typecheck |
| lookups | format, lint, typecheck |
| store | format, lint, typecheck |
| cli | format, lint, typecheck |
| plugin-boomdrive | format, lint, typecheck |
| site | install, format, lint, typecheck |
| root | format, licenses |

`root:licenses` warned of `no-license-field` for the path crates of
`livestore`, `livestore-sync`, `livestore-sqlite` and `livestore-sync-cf`, as
before this change, and ended `licenses ok`.

No gate runs a test (record 0004), and this stage ran no suite beyond
the gate: the tests named below are read against their scenarios, not run
here.

## OpenSpec

- `openspec instructions apply --change headwater-says-which-packages-a-repository-takes --json`:
  state `all_done`, tasks 1.1 to 1.5 and 2.1 to 3.3 each done.
- `openspec validate headwater-says-which-packages-a-repository-takes --strict`:
  `Change 'headwater-says-which-packages-a-repository-takes' is valid`.

## Requirements and scenarios

### tiers-declaration

| requirement / scenario | met by |
|---|---|
| Updates ignore names what the repository takes no update of | `Updates`, `Config::ignores` in `crates/headwater-core/src/config.rs` |
| One package outright | `config::tests::takes_ignore_names_one_package_outright` |
| A prefix | `config::tests::takes_ignore_names_a_prefix` |
| No updates table | `config::tests::takes_no_updates_table_takes_every_identity` |
| An ignore entry of no form refuses the file | `Config::parse`'s refusal, `is_ignore_prefix`, `deny_unknown_fields` on `Updates` |
| An ignore entry of no form | case `updates-ignore-of-no-form` |
| An ignore entry with a version | case `updates-ignore-with-a-version` |
| An unknown key under updates | case `updates-unknown-key`, all under `c7_each_refusal_of_the_tiers_declaration` (13 cases) |

### scan-report

| requirement / scenario | met by |
|---|---|
| A dependency the repository ignores is reported whole | `DependencyReport::ignored` in `report.rs`, every other field as before |
| An ignored package with a newer release | `takes_report_an_ignored_package_is_reported_whole`, the JSON form's `ignored` among it |
| A package no entry names | `takes_report_a_package_no_entry_names_is_taken` |

### command-line

| requirement / scenario | met by |
|---|---|
| The text marks a dependency the repository takes no update of | `dependency_text` in `crates/headwater/src/render.rs` |
| An ignored package in the text | `takes_text_marks_an_ignored_package` |

### release-captures

| requirement / scenario | met by |
|---|---|
| Each capture names the repositories it is offered to | `drive::releases` in `crates/headwater-core/src/drive.rs`; `offered_to` in the plugin's `facts` |
| Two repositories take one release | `takes_drive_two_repositories_take_one_release`; the pack in `takes_capture_two_repositories_offer_one_release` |
| A repository that ignores the package | `takes_drive_a_repository_that_ignores_is_not_offered` |
| A repository at the release | `takes_drive_a_repository_at_the_release_is_not_offered` |
| No repository takes the release | `takes_drive_no_repository_takes_the_release`; `takes_capture_no_repository_takes_it_carries_no_offered_to` with the pack |
| A release several repositories use states the oldest pin's facts | `oldest_pin` and `advisories` in `drive.rs`; `takes_drive_property_offered_to_and_the_oldest_pin` over every input |
| Two pins of one release | `takes_drive_the_oldest_pin_states_the_facts` |
| An advisory naming the newer pin alone | `takes_drive_an_advisory_naming_the_newer_pin_alone` |
| An older pin in a repository that ignores the package | `takes_drive_an_ignoring_repositorys_older_pin_states_nothing` |
| Steps by hand since the oldest pin | `takes_capture_steps_since_the_oldest_pin` |
| The raw material names each repository that uses an older version | `repository_use` in `plugins/boomdrive/src/lib.rs` |
| Two repositories in the raw material | `takes_capture_repositories_json_names_each_repository` |
| The adapter's declaration | `plugins/boomdrive/adapter.toml`, `config.schema.json` (`repositories`, `minItems` 1, `not` both) |
| The declaration read | `c1_the_declaration_reads` |
| The configuration's schema | `c1_the_configurations_schema_admits_repository_and_drive` |
| A run reads each checkout its configuration names | `capture::configured`, `checkouts`, `named`, `run` in `crates/headwater/src/capture.rs` |
| The configuration names the checkout | `c1_the_binarys_capture_passes_the_pack` |
| The configuration names the drive | `c1_the_configuration_names_the_drive` |
| The configuration names the drive's checkouts | `takes_capture_reads_each_checkout_the_configuration_names` |
| A checkout that names no repository | `takes_capture_a_checkout_with_no_origin_fails_by_its_path` |
| Two checkouts of one repository | `takes_capture_a_second_checkout_of_one_repository_fails` |
| One capture per newer release | `drive::releases`, the plugin's `key` with `DriveRelease::label` |
| Two newer releases of sluice | `c12_one_capture_per_newer_release_passes_the_pack` |
| The same release on every run | `s6_the_same_release_keeps_its_key` and `s6_a_capture_an_hour_later_asks_nothing_and_offers_the_same_keys` |
| A watch-list entry's key | `s11_a_watch_list_entry_keeps_its_labels_key` |
| One release two repositories pin | `takes_capture_two_repositories_offer_one_release` |
| A label from a repository at the release | `takes_drive_a_label_from_a_repository_at_the_release` |
| The raw material and the excerpt | `capture` in the plugin: `release.json` of the stated use, the assertion over `stated_uses`, places under their repository |
| A patch release's excerpt | `c12_one_capture_per_newer_release_passes_the_pack`, its assertion and places as the spec gives them |
| Two repositories in the excerpt | `takes_capture_two_repositories_in_the_excerpt` |
| The facts travel in the offer | `facts` in the plugin over `DriveRelease::facts` |
| A level in the facts | `c12_one_capture_per_newer_release_passes_the_pack` |
| Advisories in the facts, No advisory names the pin | `seventy_one_a_captures_facts_name_its_advisories` |
| The completion names what could not be listed | `run` in the plugin, each `why` prefixed by its repository; checkout failures first in `capture::run` |
| A tarball input and an unreached lookup | `c12_one_capture_per_newer_release_passes_the_pack` |
| A repository no lookup is asked about | `c1_the_binarys_capture_passes_the_pack` |
| An unreached advisory lookup | `eighteen_an_unreached_advisory_lookup_fails_its_dependency_and_keeps_its_captures`, its `why` now `boomdrivedev/flume: osv: HTTP 503` |
| A failure names its repository | `takes_capture_a_failure_names_its_repository` |
| A run offers no release its acknowledgements leave out | acknowledged releases are absent from a report's `newer`, so from `uses` |
| A dismissed release | `twenty_one_a_capture_offers_no_dismissed_release` |
| A release dismissed in one repository | `takes_drive_a_release_dismissed_in_one_repository` |

## Records and docs

- `docs/adr/0018` to `0021` are written, and `boom show` answers each of
  `updates-ignore-names-a-package-or-a-prefix-and-a-scan-still-reports-it`,
  `the-capture-adapters-configuration-names-the-drives-checkouts`,
  `a-release-several-repositories-use-states-the-oldest-pins-facts` and
  `a-capture-names-each-repository-in-its-raw-material-excerpt-and-failures`
  as proposed, binding headwater, none accepted yet.
- The README and CLAUDE.md name `[updates] ignore` and the capture of each
  checkout; the site's how-it-works page gives `[updates] ignore` with
  left-pad, and how-it-fits gives `repositories`, `offered_to` and the
  default rules' `<repository>`.
