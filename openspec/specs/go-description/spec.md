# go-description Specification

## Purpose
The Go dependency description (C.2): the requirements of each tracked
`go.mod` that are not marked indirect, each pinned at the version it
names.

## Requirements

### Requirement: The direct requirements of a go.mod

The description SHALL read each requirement of every `go.mod` the
checkout tracks, in a `require` block or on a `require` line, located at
`<path>:<line>` and labelled by its module path, and SHALL read none
marked `// indirect` (40, 53, C.2).

#### Scenario: An indirect requirement

- **WHEN** `go.mod` requires `golang.org/x/text v0.14.0` and `golang.org/x/sys v0.20.0 // indirect`
- **THEN** `golang.org/x/text` is a declaration and `golang.org/x/sys` is none

### Requirement: A Go identity and its pin

A requirement SHALL have the identity `pkg:golang/<module>` and the pin
the version it names, in its normal spelling, with no range. A `go.mod`
that does not parse SHALL be one unread declaration at its path (1, 2, 3,
C.1, C.2).

#### Scenario: A module and its version

- **WHEN** `go.mod` requires `github.com/spf13/cobra v1.8.1`
- **THEN** its identity is `pkg:golang/github.com/spf13/cobra` and its pin `1.8.1`

#### Scenario: A pseudo-version

- **WHEN** `go.mod` requires `example.com/tool v0.0.0-20240101120000-abcdef123456`
- **THEN** its pin is `0.0.0-20240101120000-abcdef123456`

#### Scenario: A go.mod that does not parse

- **WHEN** `go.mod` holds `requires github.com/spf13/cobra v1.8.1`, no directive of Go's, or a `replace (` block never closed
- **THEN** the description reads no requirement from it and one unread declaration at `go.mod`

### Requirement: The move Go spells

The move to a version SHALL be `go get <module>@v<version>` (66, C.2).

#### Scenario: Moving cobra

- **WHEN** the move of `github.com/spf13/cobra` to `1.9.0` is asked for
- **THEN** it is `go get github.com/spf13/cobra@v1.9.0`
