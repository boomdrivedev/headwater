# release-files Specification

## Purpose
Whether the file that an archive input would name at a newer version is
there yet. A dependency channel moves to a version a few minutes before the
version's files are on the tool's GitHub release or on timber's registry,
so a move made in that time cannot be locked.

## Requirements

### Requirement: A file's new address is the one its move writes

The address asked about for an archive input SHALL be the one that its
move to the version would write: its own address at the version's tag,
with the new version in the file's name where the name holds the old one.

#### Scenario: A file named for its version

- **WHEN** an archive input is at `https://github.com/acme/cli/releases/download/v1.2.3/cli-1.2.3-x86_64-linux.tar.gz`, and its move to 1.3.0 is spelled at the tag `v1.3.0`
- **THEN** the address asked about is `https://github.com/acme/cli/releases/download/v1.3.0/cli-1.3.0-x86_64-linux.tar.gz`

### Requirement: A file is asked for by GET, and its body is not read

headwater SHALL ask for a file by the method GET alone, following each
redirect by GET, and SHALL take the answer from the last status without
reading the body. A status of 200 to 299 SHALL say that the file is there,
and 404 that it is not. Any other status, or no answer in thirty seconds,
SHALL say that it is not known, with why.

#### Scenario: A server that refuses HEAD

- **WHEN** a server answers GET of a file with 200 and each other method with 404
- **THEN** the file is there

#### Scenario: A large file

- **WHEN** a server answers GET with 200 and a `Content-Length` of one gigabyte, and sends none of the body
- **THEN** the file is there, and the answer does not wait for the body

#### Scenario: A server's fault

- **WHEN** a server answers GET with 503
- **THEN** it is not known whether the file is there, and the reason names `HTTP 503`

### Requirement: A file is asked for in the first hour alone

headwater SHALL ask for a file only where the dependency's channel is a
timber channel that moved to the version less than an hour ago. After that
hour it SHALL ask for none, and the lock says whether the file is there.
It SHALL ask for each distinct address of a dependency once in a run.

#### Scenario: A version of this morning

- **WHEN** `stable` moved to cli 1.3.0 at 09:00, and a run at 10:00 finds `cli-x86_64-linux` at `v1.2.3`
- **THEN** the run asks for no file of cli

#### Scenario: A tool with no channel

- **WHEN** `.config/headwater.toml` names no entry for `pkg:github/acme/cli`, whose file the flake takes at `v1.2.3`
- **THEN** no run asks for a file of cli
