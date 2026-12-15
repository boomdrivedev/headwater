## ADDED Requirements

### Requirement: A dependency the repository ignores is reported whole

Each dependency SHALL say whether `[updates] ignore` names it, as
`ignored`, true or false. A dependency `ignore` names SHALL be reported
as every other is, with every release newer than its pin, its
advisories and its tier, since the pin alone decides what is new (9,
35; `a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when`).

#### Scenario: An ignored package with a newer release

- **WHEN** `[updates] ignore` names `pkg:npm/left-pad`, pinned at `1.2.0`, and npm lists `1.3.0`
- **THEN** the report holds `pkg:npm/left-pad` marked `ignored` true, with `1.3.0` newer

#### Scenario: A package no entry names

- **WHEN** `[updates] ignore` names `pkg:npm/left-pad`, and `pkg:npm/lodash` is declared
- **THEN** `pkg:npm/lodash` is marked `ignored` false
