## ADDED Requirements

### Requirement: The text gives each file that is not there yet

The text for a person SHALL give, under a newer release, one line for each
of its missing files, with the file's address and the reason.

#### Scenario: One missing file

- **WHEN** a scan's newer release 1.3.0 of cli has the missing file `https://github.com/acme/cli/releases/download/v1.3.0/cli-aarch64-darwin.tar.gz`, with the reason `HTTP 404`
- **THEN** the text gives, under that release, `not there yet: https://github.com/acme/cli/releases/download/v1.3.0/cli-aarch64-darwin.tar.gz (HTTP 404)`
