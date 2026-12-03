# python-description Specification

## Purpose
The Python dependency description (C.2): the project dependencies and
dependency groups of each tracked `pyproject.toml`, and the requirements
of each tracked `requirements*.txt`, pinned by `uv.lock`, `poetry.lock` or
an exact requirement.

## Requirements

### Requirement: The declarations of a pyproject.toml

The description SHALL read, in every `pyproject.toml` the checkout
tracks, each requirement of `[project] dependencies`, of every extra in
`[project.optional-dependencies]` and of every group in
`[dependency-groups]`, each located by its table and its name, and
labelled by its name (40, 53, C.2).

#### Scenario: A group and an extra

- **WHEN** `pyproject.toml` lists `fastapi>=0.110` in `[project] dependencies`, `uvicorn` in the extra `server` and `pytest` in the group `dev`
- **THEN** `fastapi`, `uvicorn` and `pytest` are each a declaration, located at `pyproject.toml#/project/dependencies/fastapi`, `pyproject.toml#/project/optional-dependencies/server/uvicorn` and `pyproject.toml#/dependency-groups/dev/pytest`

### Requirement: The declarations of a requirements file

The description SHALL read each requirement line of every
`requirements*.txt` the checkout tracks, located at `<path>:<line>`. An
option line, a comment and an editable path SHALL be no declaration, and
a line that does not parse as a requirement SHALL be unread with the
reason (1, 40, C.2).

#### Scenario: Options and a broken line

- **WHEN** `requirements-dev.txt` holds `--index-url https://example.com/simple`, `# tools`, `ruff==0.6.9` and `ruff ===`
- **THEN** `ruff==0.6.9` is a declaration at `requirements-dev.txt:3`, and line 4 is unread with the reason

### Requirement: A Python identity

A requirement SHALL have the identity `pkg:pypi/<name>`, its name
normalised as PyPI normalises it: lowercased, each run of `-`, `_` and
`.` read as one `-`. A requirement naming a GitHub URL SHALL have
`pkg:github/<owner>/<repo>`, and one naming any other URL SHALL be
unread, naming the URL (2, C.1, C.2).

#### Scenario: A name spelled otherwise

- **WHEN** `pyproject.toml` lists `Typing_Extensions>=4.8`
- **THEN** its identity is `pkg:pypi/typing-extensions`, labelled `Typing_Extensions`

### Requirement: The pin is the lock's version or an exact requirement

The pin SHALL be the version `uv.lock` or `poetry.lock`, found in the
file's directory or the nearest one above it, resolves for the name;
else the one version a `==` specifier names; else unknown, saying why.
The range SHALL be the requirement's specifiers. Where the lock names the
index the version came from, the declaration SHALL carry it. A
requirement on GitHub SHALL be pinned so too: its ref SHALL give its tag
scheme where it spells a tag, and never its pin (3, 40, 56, C.1, C.2).

#### Scenario: A uv lock

- **WHEN** `pyproject.toml` lists `fastapi>=0.110` and `uv.lock` resolves `fastapi` to `0.115.4` from the registry `https://pypi.org/simple`
- **THEN** the pin is `0.115.4`, the range `>=0.110`, and the declaration carries that index

#### Scenario: An exact requirement and a loose one with no lock

- **WHEN** `requirements.txt` holds `ruff==0.6.9` and `httpx>=0.27` and no lock stands above it
- **THEN** the pin of `ruff` is `0.6.9`, and that of `httpx` is unknown, saying no lock resolves it and no `==` names one version

#### Scenario: A GitHub requirement at a commit

- **WHEN** `requirements.txt` holds `tool @ git+https://github.com/acme/tool.git@4b7bdae` and `uv.lock` resolves `tool` to `1.2.0` from that repository
- **THEN** `pkg:github/acme/tool` is pinned at `1.2.0`, with no tag scheme and no index

#### Scenario: An exact version beside a bound

- **WHEN** `requirements.txt` holds `ruff==0.6.9,<1` and no lock stands above it
- **THEN** the pin of `ruff` is `0.6.9`, and its range `==0.6.9, <1`

### Requirement: A lock that does not parse is unread

A `uv.lock` or `poetry.lock` that does not parse SHALL make every
declaration it would pin unread, naming the lock and the reason (1, C.2).

#### Scenario: A broken uv.lock

- **WHEN** `uv.lock` is not TOML beside a `pyproject.toml` listing `fastapi`
- **THEN** `fastapi` is unread, naming `uv.lock`

### Requirement: The move uv spells

The move to a version SHALL be `uv lock --upgrade-package <name>` (66,
C.2).

#### Scenario: Moving fastapi

- **WHEN** the move of `fastapi` to `0.116.0` is asked for
- **THEN** it is `uv lock --upgrade-package fastapi`
