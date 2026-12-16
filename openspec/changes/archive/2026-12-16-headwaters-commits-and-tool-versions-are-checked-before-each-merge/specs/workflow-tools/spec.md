## ADDED Requirements

### Requirement: devenv.nix asserts the version of bun and of Biome

`devenv.nix` SHALL name the version of bun and of Biome that the devenv
shell takes, and SHALL assert each on nixpkgs' package
(`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: devenv.lock moves bun or Biome

- **WHEN** devenv.lock locks a nixpkgs whose bun or Biome is not the version that `devenv.nix` names
- **THEN** the devenv shell fails to evaluate, in the change that moves it

### Requirement: root:workflow-tools holds the workflows' bun and Biome to devenv.nix's pins

The task `root:workflow-tools` SHALL read each workflow under
`.github/workflows` and `devenv.nix`, and SHALL fail where a step of
`oven-sh/setup-bun` names a `bun-version`, or a step of
`biomejs/setup-biome` a `version`, other than the one `devenv.nix`
asserts, or none. It SHALL read files alone, and SHALL be tagged
`check-static`, so each branch's gate runs it.

#### Scenario: The tree as it lands

- **WHEN** `root:workflow-tools` runs over the tree
- **THEN** it passes: the bun steps of `ci.yml` and `pages.yml` name bun 1.4.2 and the Biome step of `ci.yml` names Biome 2.5.13, the versions that `devenv.nix` asserts

#### Scenario: A workflow's bun differs from the pin

- **WHEN** a step of `oven-sh/setup-bun` names a `bun-version` other than the one `devenv.nix` asserts, or names none
- **THEN** `root:workflow-tools` fails and names the workflow, the step's line, the version it names and the version `devenv.nix` asserts

#### Scenario: A workflow's Biome differs from the pin

- **WHEN** a step of `biomejs/setup-biome` names a `version` other than the one `devenv.nix` asserts, or names none
- **THEN** `root:workflow-tools` fails and names the workflow, the step's line, the version it names and the version `devenv.nix` asserts

#### Scenario: The pin moves

- **WHEN** `devenv.nix` asserts another bun or Biome and the workflows are left as they were
- **THEN** `root:workflow-tools` fails for each step of that tool

#### Scenario: devenv.nix asserts no version

- **WHEN** `devenv.nix` asserts no version of `pkgs.bun` or of `pkgs.biome`
- **THEN** `root:workflow-tools` fails and says which

## REMOVED Requirements

### Requirement: The job conventional runs convco's own release

**Reason**: One convco checks every commit. The commit hook's convco
checks each commit at the gate, through `root:commits` (spec
`versioning`), so CI checks no commit.

**Migration**: `devenv shell -- moon run root:commits` checks the
commits since the newest release tag by hand.
