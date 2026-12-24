# Spec Delta

## MODIFIED Requirements

### Requirement: Every capture of headwater's matches one rule

For every level a capture can hold, `patch`, `minor`, `major`,
`prerelease` or `undecided`, every form of its advisories, a list or each
word that headwater gives where no advisory names the release, and a
lookup that is timber or another, one of the plugin's rules SHALL match,
as one test over every such case shows. The test SHALL take the words
from the code that gives them
(`a-rule-over-every-input-is-one-property-test`).

#### Scenario: Every level and every advisories form

- **WHEN** a capture of source `release` holds each level with each form of advisories, from timber and from npm
- **THEN** a rule matches each one, and the rule that matches first launches `headwater/bump` only for a patch or a minor

#### Scenario: A new word

- **WHEN** headwater gives a new word where no advisory names a release, and the rules do not leave it out
- **THEN** the test fails until they do
