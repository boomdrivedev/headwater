## ADDED Requirements

### Requirement: The text marks a dependency the repository takes no update of

Without `--json`, the scan SHALL say on the line of each dependency
`[updates] ignore` names that the repository takes no update of it, and
SHALL give its releases as it gives every other dependency's (35;
`a-repository-says-which-packages-it-takes-and-the-drives-rules-say-when`).

#### Scenario: An ignored package in the text

- **WHEN** `[updates] ignore` names `pkg:npm/left-pad`, pinned at `1.2.0`, npm lists `1.3.0`, and `headwater scan` runs with no flags
- **THEN** the line of `pkg:npm/left-pad` says `takes no update ([updates] ignore)`, and `1.3.0` is given under it
