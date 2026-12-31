---
number: 33
title: The program writes its adapter's declaration with its full path
status: proposed
date: 2026-12-30
decision-makers:
- the fix headwaters-adapter-names-its-program-by-its-full-path's code stage, which wrote it into `headwater_boomdrive::declaration`
---

# The program writes its adapter's declaration with its full path

Status: proposed, until the user has seen it as a record. That what installs
the adapter writes the program's full path, that an update moves it, and that
no file of the repository names the path of one computer, is what the fix was
asked for. How is its own, so cheap to change. Nothing here is proposed to
Boom.

## Context and problem statement

millpond trusts an adapter only where its declaration names the program by an
absolute path (its spec `update-limit`). The plugin's `adapter.toml` names
`headwater` alone. The path differs from computer to computer: a path of the
Nix store, a link in a profile or in Homebrew's `bin`, or an own build's.

## Considered options

Each decision below lists its options, the one taken first.

## Decision outcome

### D1. `headwater adapter --into <folder>` writes the installed declaration

The program holds the plugin's declaration and schema, and writes both, so an
installed declaration is always of the program that it names. One command
serves each way to install headwater, an archive that holds the program alone
among them.

- Not taken: a package of the flake that writes the path. It serves Nix alone.
- Not taken: an install script beside the archive. It is a second file to
  fetch, of a version of its own.
- Not taken: a placeholder in the plugin's file. A copy with nothing written
  into it would run on no computer, where today's runs without trust.

### D2. The path is the one that the command was started by, no link followed

An update moves a profile's or Homebrew's link to the new program, and may
delete the file that the link led to. The path must lead to the running
program, so a name that leads elsewhere is refused.

- Not taken: the running program's own file, which on Linux is the link's
  target, and so the version that the next update replaces.

### D3. A file that declares another adapter is left as it is

The command replaces headwater's own declaration, and refuses to write where
that would lose another's.

### Consequences

- Good: the adapter as installed is one that millpond trusts, once the host's
  own settings list it.
- Bad: what copies the plugin's folder as it is, as Boomdrive's set does, gives
  the bare name until it runs the command, once for each version that it
  installs at a path of its own.
