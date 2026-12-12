## ADDED Requirements

### Requirement: A git dependency's revision is the commit Cargo.lock resolves

A `git` dependency's declaration SHALL carry the commit `Cargo.lock`
resolves for its package, the text after `#` in the lock entry's
`source`, so a branch can be asked about it; and none where the lock
resolves none (C.2; `pin`).

#### Scenario: weir at a revision

- **WHEN** `Cargo.toml` names `weir-capture = { git = "https://github.com/boomdrivedev/weir", rev = "4b7bdae" }`, and `Cargo.lock`'s entry for `weir-capture` has the source `git+https://github.com/boomdrivedev/weir?rev=4b7bdae#4b7bdae0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6`
- **THEN** its pin is unknown, naming the revision, and its declaration carries the revision `4b7bdae0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6`

#### Scenario: No lock entry

- **WHEN** `Cargo.toml` names a git dependency and `Cargo.lock` holds no entry for its package
- **THEN** its declaration carries no revision
