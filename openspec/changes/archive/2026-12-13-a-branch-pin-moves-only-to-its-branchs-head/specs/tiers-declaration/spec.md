## MODIFIED Requirements

### Requirement: The binding names the dependency descriptions

`[binding] dependency_descriptions` SHALL name the dependency descriptions
bound, by the names `nix-flake`, `devenv`, `npm`, `python`, `cargo`,
`go`, `mise`, `github-actions`, `container-images` and `watch-list`;
where it is absent, every description that recognises a file the
checkout tracks is bound. A name that is none of these SHALL refuse the
file, read as no file with the reason naming it (51, 67, C.7).

#### Scenario: Two descriptions named

- **WHEN** `[binding] dependency_descriptions` names `npm` and `watch-list`
- **THEN** the npm and watch-list descriptions are bound, and no other is read

#### Scenario: A misspelt description

- **WHEN** `[binding] dependency_descriptions` names `npn`
- **THEN** the tiers declaration is unread, its reason naming `npn`, and the checkout is read as if no `.config/headwater.toml` stood

#### Scenario: The devenv description named

- **WHEN** `[binding] dependency_descriptions` names `devenv` alone
- **THEN** the devenv description is bound, and no other is read
