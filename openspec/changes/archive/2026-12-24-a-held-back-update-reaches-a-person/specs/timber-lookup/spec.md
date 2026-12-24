# Spec Delta

## MODIFIED Requirements

### Requirement: A version whose answer could not be read is given with the reason

Where timber answers of a version of the component that it could not read
whether the version breaks something, or answers in a form that headwater
does not know, the lookup SHALL give that version beside those that break
something, with the reason, and SHALL never read it as no break (43;
`absent-refused-and-unreadable-are-three-answers`). The reason SHALL name
the repository whose checkout timber reads it through, and the command
there that lets it, `timber status --page`.

#### Scenario: An index that timber could not read

- **WHEN** timber answers for sluice 0.97.5 that its word is unreadable, with `the store did not answer`, and that 0.98.0, `stable`'s head, holds no breaking change
- **THEN** the lookup lists 0.98.0, and gives 0.97.5 beside it as unread, with `the store did not answer`

#### Scenario: An unknown form

- **WHEN** timber's answer gives, for sluice 0.98.0, the text `perhaps` where it says whether the version breaks something
- **THEN** the lookup gives 0.98.0 as unread, naming `perhaps`

#### Scenario: A repository with no checkout on the computer

- **WHEN** timber answers of 0.98.0 that no command run in a checkout of acme/app on this host has named it
- **THEN** the reason gives those words, and says to run `timber status --page` in a checkout of acme/app on the computer where headwater runs
