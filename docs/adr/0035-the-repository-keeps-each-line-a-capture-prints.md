---
number: 35
title: The repository keeps each line a capture prints
status: proposed
date: 2026-12-30
decision-makers:
- the fix headwater-keeps-the-lines-of-its-capture-as-files, in its code stage
---

# The repository keeps each line a capture prints

Status: proposed, until the user has seen it as a record. That headwater keeps
the lines as files, held by a test, is what the fix was asked for. The form of
the files is this stage's own choice, and cheap to change.

## Context and problem statement

millpond reads the lines of `headwater capture`. A change of their form
reached it only once a run failed there. The tools of the set share one form
for this: a folder `answers/` in the repository of the tool that prints, whose
files the reader's own test gives to its reader.

## Decision outcome

`answers/capture/` holds one file for each sort of line, made by the library
call that the command runs, on made-up upstreams.

- **One line in each file.** A reader takes a line at a time, and a failure
  then names one file and one field. Not taken: a run's whole output in one
  file, which would hide the sort that failed.
- **The refusal holds standard error.** A refused run prints no line, and
  millpond keeps its last words. The file ends in `.txt`, so that no reader
  takes it for a line. Not taken: an empty file, which would tell a reader
  nothing.
- **An example makes them.** `moon run command:answers` runs the example
  `answers`, and the test compares with the same code. Not taken: a variable
  that makes the test write, since a test then changes files of the tree.

### Consequences

- Good: a change of a line shows in the diff of the commit that makes it.
- Bad: each change of the words of a line needs the files made anew.
