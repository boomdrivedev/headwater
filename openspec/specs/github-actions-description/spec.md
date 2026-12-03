# github-actions-description Specification

## Purpose
The GitHub Actions dependency description (C.2): each action a tracked
workflow under `.github/workflows` uses, as `pkg:github/<owner>/<repo>`,
pinned at the tag or version its `uses:` names.

## Requirements

### Requirement: Each uses of a workflow

The description SHALL read each `uses:` value of every `.yml` and
`.yaml` file under `.github/workflows` the checkout tracks, located at
`<path>:<line>` and labelled by the value before its `@`. A local action,
`./<path>`, SHALL be no declaration, and a `docker://` image SHALL be read
as the container image description reads a `FROM` (40, 53, C.2).

#### Scenario: A step and a reusable workflow

- **WHEN** `ci.yml` holds `- uses: actions/checkout@v4.2.2` on line 12, `uses: acme/workflows/.github/workflows/build.yml@v1.4.0` on line 30 and `- uses: ./.github/actions/setup` on line 14
- **THEN** checkout is declared at `.github/workflows/ci.yml:12` and acme's workflows at line 30, and line 14 is no declaration

### Requirement: An action's identity

A `uses:` of `<owner>/<repo>` or `<owner>/<repo>/<path>` SHALL have the
identity `pkg:github/<owner>/<repo>`. A value that names no owner and
repository SHALL be unread with the reason (1, 2, C.2).

#### Scenario: An action in a subdirectory

- **WHEN** a workflow uses `github/codeql-action/init@v3.27.0`
- **THEN** its identity is `pkg:github/github/codeql-action`

### Requirement: The pin is the tag or version named

The pin SHALL be the version the ref spells as a tag, with the text before
its first digit as the tag scheme. A ref that spells a version of fewer
than three numbers, a tag that moves with each release, SHALL give an
unknown pin naming it, as a branch and a commit SHALL (3, C.1, C.2).

#### Scenario: A full version, a major tag and a commit

- **WHEN** workflows use `actions/checkout@v4.2.2`, `actions/setup-node@v4` and `actions/cache@6849a6489940f00c2f30c0fb92c6274307ccb58a`
- **THEN** checkout is pinned at `4.2.2`, setup-node's pin is unknown naming the moving tag `v4`, and cache's is unknown naming the commit

### Requirement: An action has no move

An action's move SHALL be none; a fixer moves the `uses:` line the
declaration names (26, 66, C.2).

#### Scenario: Moving checkout

- **WHEN** the move of `actions/checkout` to `4.3.0` is asked for
- **THEN** there is none
