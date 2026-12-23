---
id: SVC-0003
context: service
epic: SVC
title: Commands and the Walkthrough
type: shell
wave: 5
branch: story/SVC-0003-commands
model_tier: mid
paths:
  - crates/service/Cargo.toml
  - "crates/service/src/api/commands/**"
  - crates/service/src/api/mod.rs
  - crates/service/tests/commands.rs
depends_on: [SVC-0001, CORE-0004]
decisions: [D-10, D-20, D-49, D-50, D-52, D-53]
blocked_by_oq: []
acceptance:
  - "Opening a Repository and then a Pull request makes it the open one, with the Marker on Step 1 and progress 0 of 3"
  - "Moving the Marker, setting and clearing Understood and setting Narration each return the new state, and an unknown Step or too long a Narration returns the Core's error and leaves the state as it was"
  - "After a restart on the same data folder, opening the same Pull request gives the Marker, the Understood marks and the Narration as they were left"
  - "On start, the last Repository and Pull request are given back; with none, or a Repository that is no longer there, none is"
  - "A command that names a Pull request that is not the open one, or comes when none is open, returns NotOpen and changes nothing"
  - "A failed open returns its typed error and leaves the Pull request that was open as it was"
  - "A listener is told once after each accepted command, whoever sent it, and never after a refused one"
  - "Each command writes one log line with its name, its duration and its outcome, and no Narration or source text"
tasks:
  - "The service handle and what is open"
  - "The four Walkthrough commands"
  - "Restart and the last opened"
  - "The listener"
---

## Intent
The window and the Narrator change things only through these commands, so neither holds a rule and both see the same state.

## Interface
A handle that the window's thread and the socket's can share. Commands: open a Repository, open a Pull request, move the Marker, set Understood, clear Understood, set Narration. Opening the same Pull request again adds no second Opened event unless its Steps differ.

## Notes
The listener is what lets the window show Narration as it arrives (APP-0005) without either crate reaching into the other. Commands are tried against the service of the fixture, not a stand-in.

## Out of scope
Everything that only reads (SVC-0005). Who may send what (SVC-0004).
