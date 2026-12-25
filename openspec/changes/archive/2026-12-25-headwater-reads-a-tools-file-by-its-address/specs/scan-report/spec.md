## ADDED Requirements

### Requirement: A newer release names each file that is not there yet

A newer release SHALL give, as `missing_files`, each file of it that an
archive input of the repository would name and that was not shown to be
there when the run asked, with its `address` and the `reason`. The list
SHALL be empty where the run asked for none, and the release SHALL stay
among the newer ones.

#### Scenario: One file of two

- **WHEN** a flake takes two files of cli at `v1.2.3`, `stable` moved to 1.3.0 two minutes ago, and at `v1.3.0` the file for `x86_64-linux` answers 200 and the one for `aarch64-darwin` 404
- **THEN** the newer release 1.3.0 gives `missing_files` `[{"address": "https://github.com/acme/cli/releases/download/v1.3.0/cli-aarch64-darwin.tar.gz", "reason": "HTTP 404"}]`

#### Scenario: A file that could not be asked for

- **WHEN** in the same case the file for `aarch64-darwin` answers 503
- **THEN** `missing_files` names that file with the reason `HTTP 503`
