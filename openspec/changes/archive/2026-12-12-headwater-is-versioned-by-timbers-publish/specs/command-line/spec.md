## REMOVED Requirements

### Requirement: The binary names its version and revision

**Reason**: A binary names its revision and its build, never a version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`),
and no file of the tree gives one for it to name.
**Migration**: `versioning`'s "The binary names its revision and its
build": `headwater --version` prints `headwater revision <revision>,
built by <compiler> for <target>`.
