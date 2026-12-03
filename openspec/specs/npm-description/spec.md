# npm-description Specification

## Purpose
The npm dependency description (C.2): the dependencies each tracked
`package.json` declares, pinned at the version the lockfile beside it
resolves, with the range each declares and the move npm spells.

## Requirements

### Requirement: The declarations of a package.json

The description SHALL read, in every `package.json` the checkout tracks,
each entry of `dependencies`, `devDependencies` and
`optionalDependencies`, and none of `peerDependencies`, each located at
`<path>#/<field>/<name>` and labelled by its name (40, 53, C.2).

#### Scenario: A peer dependency

- **WHEN** a `package.json` names `react` under `dependencies`, `vitest` under `devDependencies`, `fsevents` under `optionalDependencies` and `react-dom` under `peerDependencies`
- **THEN** `react`, `vitest` and `fsevents` are declarations and `react-dom` is none

### Requirement: An npm identity

A declaration that names a registry range SHALL have the identity
`pkg:npm/<name>`, its scope percent-encoded as the namespace; an alias
`npm:<other>@<range>` SHALL have `<other>`'s, and the npm protocol with a
range alone, `npm:<range>`, the declared name's. One that names neither
the registry nor GitHub, and is not the repository's own, SHALL be
unread, naming what it says (1, 2, C.1, C.2).

#### Scenario: A scoped package

- **WHEN** `package.json` names `@babel/core` at `^7.24.0`
- **THEN** its identity is `pkg:npm/%40babel/core` and its range `^7.24.0`

#### Scenario: The npm protocol with a range alone

- **WHEN** `package.json` names `react` at `npm:^18.2.0`
- **THEN** its identity is `pkg:npm/react` and its range `^18.2.0`

#### Scenario: A workspace package and a tarball URL

- **WHEN** `package.json` names `@acme/ui` at `workspace:*` and `left-pad` at `https://example.com/left-pad.tgz`
- **THEN** `@acme/ui` is no declaration, and `left-pad` is unread naming the URL

### Requirement: A dependency on GitHub

A declaration naming GitHub with `github:`, with npm's shorthand
`<owner>/<repo>`, or with a `git` URL whose host is `github.com` SHALL
have the identity `pkg:github/<owner>/<repo>` (1, C.1, C.2).

#### Scenario: npm's GitHub shorthand

- **WHEN** `package.json` names `cli` at `acme/cli#v1.2.0`
- **THEN** its identity is `pkg:github/acme/cli`, its tag scheme's prefix `v`

### Requirement: The repository's own package is no declaration

An entry naming `workspace:`, `file:` or `link:`, or a path written bare
from `./`, `../`, `/` or `~/`, which npm reads as `file:`, SHALL be the
repository's own and no declaration (2, C.2).

#### Scenario: A bare path

- **WHEN** `apps/web/package.json` names `shared` at `../shared`
- **THEN** `shared` is no declaration, and nothing is unread

### Requirement: The pin is the version the lockfile resolves

The pin SHALL be the version the lockfile resolves for the declaration:
the first of `package-lock.json`, `npm-shrinkwrap.json`, `bun.lock`,
`pnpm-lock.yaml` and `yarn.lock` found in the `package.json`'s directory
or the nearest one above it. With no lockfile, or one that resolves no
version for it, the pin SHALL be unknown, saying why. A dependency on
GitHub SHALL be pinned so too: its ref SHALL give its tag scheme where it
spells a tag, and never its pin (3, C.1, C.2).

#### Scenario: A package-lock.json

- **WHEN** `package.json` names `react` at `^18.2.0` and `package-lock.json` gives `node_modules/react` the version `18.3.1`
- **THEN** the pin of `react` is `18.3.1`

#### Scenario: A workspace member under the root's lock

- **WHEN** `apps/web/package.json` names `zod` and the root's `package-lock.json` gives `apps/web/node_modules/zod` the version `3.23.8`
- **THEN** the pin of `zod` declared in `apps/web/package.json` is `3.23.8`

#### Scenario: bun, pnpm and yarn

- **WHEN** one directory's `bun.lock`, another's `pnpm-lock.yaml` and a third's `yarn.lock` each resolve `react` at `^18.2.0` to `18.3.1`
- **THEN** each declaration of `react` is pinned at `18.3.1`

#### Scenario: An alias in pnpm-lock.yaml

- **WHEN** `package.json` names `react` at `npm:preact@^10.24.0` and `pnpm-lock.yaml` gives its importer's `react` the version `preact@10.24.3`
- **THEN** `pkg:npm/preact`, labelled `react`, is pinned at `10.24.3`

#### Scenario: A dependency on GitHub in pnpm-lock.yaml

- **WHEN** `package.json` names `cli` at `github:acme/cli#4b7bdae`, and `pnpm-lock.yaml` gives its importer's `cli` the version `https://codeload.github.com/acme/cli/tar.gz/4b7bdae0c1f5` and its package `cli@https://codeload.github.com/acme/cli/tar.gz/4b7bdae0c1f5` the version `1.2.0`
- **THEN** `pkg:github/acme/cli` is pinned at `1.2.0`

#### Scenario: No lockfile

- **WHEN** a `package.json` names `react` and no lockfile stands in its directory or above it
- **THEN** the pin of `react` is unknown, saying no lockfile resolves it

#### Scenario: A GitHub dependency at a commit

- **WHEN** `package.json` names `cli` at `github:acme/cli#4b7bdae` and `lint` at `github:acme/lint#semver:^1.2.0`, and `package-lock.json` gives `node_modules/cli` the version `1.2.0` and `node_modules/lint` the version `1.4.0`
- **THEN** `pkg:github/acme/cli` is pinned at `1.2.0` and `pkg:github/acme/lint` at `1.4.0`, neither with a tag scheme

#### Scenario: A lock that names no version

- **WHEN** a `package-lock.json` of the first format gives `cli`, declared at `github:acme/cli#4b7bdae`, the version `github:acme/cli#4b7bdae0c1f5`, and `react`, declared at `npm:preact@^10.24.0`, the version `npm:preact@10.24.3`, and a `bun.lock` gives `cli` the package `cli@github:acme/cli#4b7bdae`
- **THEN** each declaration of `pkg:github/acme/cli` has an unknown pin, saying its lock names no version for it, and `pkg:npm/preact` is pinned at `10.24.3`

### Requirement: A lockfile that does not parse is unread

A lockfile that does not parse SHALL make every declaration it would pin
unread, naming the lockfile and the reason, never of unknown pin (1, C.2).

#### Scenario: A broken package-lock.json

- **WHEN** `package-lock.json` holds text that is not JSON beside a `package.json` naming `react` and `zod`
- **THEN** `react` and `zod` are unread, each naming `package-lock.json`

### Requirement: The move npm spells

The move to a version SHALL be `npm update <name>` for a version inside
the declaration's range, and otherwise `npm install <name>@<version>`;
an alias's SHALL be `npm install <name>@npm:<package>@<version>`, and a
dependency on GitHub's, which has no range,
`npm install <name>@github:<owner>/<repo>#<tag>`, the tag its tag scheme
spells for the version (66, C.2).

#### Scenario: Inside and outside the range

- **WHEN** `react` is declared at `^18.2.0` and the moves to `18.3.1` and `19.0.0` are asked for
- **THEN** they are `npm update react` and `npm install react@19.0.0`

#### Scenario: An alias and a dependency on GitHub

- **WHEN** `react` is declared at `npm:preact@^10.24.0` and `cli` at `github:acme/cli#v1.2.0`, and the moves to `11.0.0` and `1.3.0` are asked for
- **THEN** they are `npm install react@npm:preact@11.0.0` and `npm install cli@github:acme/cli#v1.3.0`
