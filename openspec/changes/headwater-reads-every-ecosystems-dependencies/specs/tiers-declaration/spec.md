## ADDED Requirements

### Requirement: The binding names the dependency descriptions

`[binding] dependency_descriptions` SHALL name the dependency descriptions
bound, by the names `nix-flake`, `npm`, `python`, `cargo`, `go`, `mise`,
`github-actions`, `container-images` and `watch-list`; where it is absent,
every description that recognises one of the repository's declarations is
bound (51, 67, C.7).

#### Scenario: Two descriptions named

- **WHEN** `[binding] dependency_descriptions` names `npm` and `watch-list`
- **THEN** the npm and watch-list descriptions are bound, and no other is read
