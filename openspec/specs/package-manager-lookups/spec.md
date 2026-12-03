# package-manager-lookups Specification

## Purpose
Each ecosystem's package manager as a release lookup (C.3, 65): npm, Go
and mise by their own commands, and the configured index for Python and
Cargo, each run read-only from the checkout, so a lookup sees the
registries the repository is configured for, private ones among them.

## Requirements

### Requirement: A package manager runs read-only in the checkout

Each lookup SHALL run only the read-only commands this spec names, its
probe, `npm --version`, `go version` or `mise --version`, once a scan,
and the commands that list an identity's versions, each with the checkout
as the working directory and the asker's environment as given, entering
no shell. It SHALL send nothing of the repository beyond
the identities and versions asked about, and SHALL keep no credential
(5, 37, 38, 65, C.3).

#### Scenario: What npm is asked

- **WHEN** the npm lookup is asked about `pkg:npm/react` for a checkout
- **THEN** it runs its probe `npm --version` once and `npm view react time versions --json`, each with the checkout as its working directory, and runs no other command

### Requirement: Go keeps the asker's flags

The Go lookup SHALL run each `go list` with `-mod=readonly` among its
arguments, which Go applies after every flag of `GOFLAGS`, and SHALL give
Go no `GOFLAGS` of its own, so the asker's, from the environment or from
`go env -w`, stands as given and Go writes nothing to the checkout's
module files (5, 65, C.3).

#### Scenario: What Go is given

- **WHEN** the asker ran `go env -w GOFLAGS=-tags=integration` and the Go lookup is asked about `pkg:golang/github.com/spf13/cobra`
- **THEN** each `go list` runs as `go list -mod=readonly -m …`, and no command is given `GOFLAGS`

### Requirement: A call is bounded by the family's limit

Each command and each request to an index SHALL run no longer than the
family's limit for a try of a call to a remote, thirty seconds. An
identity whose call is stopped at the limit SHALL be unreached, saying
which call stopped and after how long (43, 64).

#### Scenario: A command that hangs

- **WHEN** `go list` gives no answer within thirty seconds for `pkg:golang/example.com/slow`
- **THEN** that identity is unreached, saying the call was stopped at thirty seconds, and every other identity asked is answered

### Requirement: A package manager that does not run

A lookup whose command is not found on the asker's path, or whose probe
fails or is stopped, SHALL say which for the identities of its ecosystem,
before any is asked, so deps.dev answers for them (43, C.3).

#### Scenario: No npm on the path

- **WHEN** no `npm` is found on the asker's path
- **THEN** the npm lookup says it does not run, and asks about no identity

#### Scenario: A probe that fails

- **WHEN** `npm --version` exits with an error and npm's words
- **THEN** the npm lookup says its probe failed, with npm's words, and not that npm is not found, and asks about no identity

### Requirement: npm's versions

The npm lookup SHALL list, for a `pkg:npm` identity, each version npm's
registry lists, dated by its publish time and linked to the version's
page on npmjs.com. An answer npm refuses SHALL be unreached with npm's
words (43, C.3).

#### Scenario: Recorded npm output

- **WHEN** npm's recorded answer for `react` lists `18.3.1` published `2024-04-26T16:42:26.496Z` and `19.0.0` published `2024-12-05T18:10:21.804Z`
- **THEN** the lookup lists both with those dates, linked to `https://www.npmjs.com/package/react/v/18.3.1` and `https://www.npmjs.com/package/react/v/19.0.0`

#### Scenario: A package npm does not know

- **WHEN** npm's recorded answer for `left-padd` is an `E404` error
- **THEN** `pkg:npm/left-padd` is unreached with npm's words

### Requirement: Go's versions

The Go lookup SHALL list, for a `pkg:golang` identity, each version `go
list -m` gives for the module, retracted ones included and marked
withdrawn, each dated by the time Go gives it and linked to its page on
pkg.go.dev, in its normal spelling (8, 10, 43, C.1, C.3).

#### Scenario: A retracted version

- **WHEN** Go's recorded answer for `github.com/klauspost/compress` lists `v1.18.1` and `v1.18.2`, with `v1.18.1` retracted
- **THEN** the lookup lists `1.18.1` marked withdrawn and `1.18.2`, each dated and linked to `https://pkg.go.dev/github.com/klauspost/compress@v1.18.2` for the second

### Requirement: mise's versions

The mise lookup SHALL list, for an identity a mise declaration names,
each version `mise ls-remote` gives for the tool as the declaration
writes it, prereleases included, with its date, link and prerelease mark
where mise gives them, and a tool on GitHub that mise links to nothing
linked to its release there by its tag scheme (10, 43, 65, C.3).

#### Scenario: A core tool

- **WHEN** node is declared `node = "22.11.0"` and mise's recorded answer lists `22.11.0` and `22.12.0` with their dates and no release link
- **THEN** `pkg:github/nodejs/node` lists both with mise's dates, each linked to its release on GitHub, `https://github.com/nodejs/node/releases/tag/v22.12.0` for the second, attested by `mise`

### Requirement: The configured Python index

The Python index lookup SHALL ask, for a `pkg:pypi` identity, the index
the declaration carries, else the one `UV_DEFAULT_INDEX`, `UV_INDEX_URL`
or `PIP_INDEX_URL` names, else PyPI's, through its JSON simple API. Each
version SHALL be dated by its first file's upload time, and marked
withdrawn where every file is yanked (8, 38, 43, C.3).

#### Scenario: A yanked version

- **WHEN** PyPI's recorded answer for `requests` holds files of `2.32.0`, all yanked, and of `2.32.2`
- **THEN** the lookup lists `2.32.0` marked withdrawn and `2.32.2`, each dated by its first file's upload time

#### Scenario: An index from the environment

- **WHEN** a declaration carries no index and `UV_DEFAULT_INDEX` names `https://pypi.example.com/simple`
- **THEN** the lookup asks `https://pypi.example.com/simple/fastapi/` and no other index

### Requirement: The configured Cargo index

The Cargo index lookup SHALL ask, for a `pkg:cargo` identity, the sparse
index of the registry the declaration carries, crates.io's where it
carries none or names crates.io's index. Each version SHALL be dated by
its publish time where the index gives one, and marked withdrawn where
yanked. A registry with no sparse index SHALL be unreached, saying so
(8, 43, C.3).

#### Scenario: A yanked crate version

- **WHEN** crates.io's recorded index entry for `serde` holds `1.0.95`, yanked, and `1.0.96`, each with its publish time
- **THEN** the lookup lists `1.0.95` marked withdrawn and `1.0.96`, dated, linked to `https://crates.io/crates/serde/1.0.96` for the second

#### Scenario: A git index

- **WHEN** a declaration carries the registry `registry+https://git.example.com/index.git`
- **THEN** the identity is unreached, saying the registry has no sparse index
