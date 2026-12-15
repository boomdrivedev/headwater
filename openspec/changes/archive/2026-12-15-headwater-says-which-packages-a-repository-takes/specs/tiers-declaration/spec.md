## ADDED Requirements

### Requirement: Updates ignore names what the repository takes no update of

`[updates] ignore` SHALL name the identities the repository takes no
update of: an entry that is a Package URL without a version names that
identity outright, and an entry ending in `/` names each identity it
begins. An identity no entry names SHALL be taken, and a file with no
`[updates]` table takes every identity (C.7;
`a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when`).

#### Scenario: One package outright

- **WHEN** `[updates] ignore` is `["pkg:npm/left-pad"]`
- **THEN** `pkg:npm/left-pad` is ignored, and `pkg:npm/left-pad-plus` and `pkg:npm/lodash` are taken

#### Scenario: A prefix

- **WHEN** `[updates] ignore` is `["pkg:github/acme/"]`
- **THEN** `pkg:github/acme/ui` and `pkg:github/acme/infra` are ignored, and `pkg:github/acmecorp/ui` is taken

#### Scenario: No updates table

- **WHEN** the file holds no `[updates]` table
- **THEN** every identity is taken

### Requirement: An ignore entry of no form refuses the file

The file SHALL be refused, naming the entry, where `[updates] ignore`
gives an entry that is neither a Package URL without a version nor a
prefix ending in `/` that begins `pkg:` and a type, or where `[updates]`
holds a key other than `ignore` (C.1, C.7).

#### Scenario: An ignore entry of no form

- **WHEN** `[updates] ignore` is `["left-pad"]`
- **THEN** the file is refused, naming `left-pad` and saying it is neither a Package URL without a version nor a prefix ending in `/`

#### Scenario: An ignore entry with a version

- **WHEN** `[updates] ignore` is `["pkg:npm/left-pad@1.3.0"]`
- **THEN** the file is refused, naming `pkg:npm/left-pad@1.3.0`

#### Scenario: An unknown key under updates

- **WHEN** the `[updates]` table holds `allow = ["pkg:npm/lodash"]`
- **THEN** the file is refused, naming `allow`
