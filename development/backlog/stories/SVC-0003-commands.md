---
id: SVC-0003
context: service
epic: SVC
title: Commands and the Walkthrough
status: done
type: shell
wave: 5
branch: story/SVC-0003-commands
model_tier: mid
paths:
  - crates/service/Cargo.toml
  - "crates/service/src/folder/**"
  - "crates/service/src/open/**"
  - "crates/service/src/api/commands/**"
  - crates/service/src/api/mod.rs
  - crates/service/tests/folder.rs
  - crates/service/tests/commands.rs
  - crates/core/src/walk/event.rs
  - crates/core/src/walk/state.rs
  - crates/core/tests/walk.rs
depends_on: [SVC-0001, CORE-0004]
decisions: [D-10, D-20, D-49, D-50, D-52, D-53, D-65, D-82, D-84, D-89, D-91, D-92]
blocked_by_oq: []
acceptance:
  - "Opening a Repository and then a Pull request makes it the open one, with the Marker on Step 1 and progress 0 of 3"
  - "Moving the Marker, setting and clearing Understood and setting Narration each return the new state; an unknown Step or too long a Narration returns the Core's error, and a command that names another Pull request than the open one, or comes when none is open, returns NotOpen; each leaves the state as it was"
  - "After a restart on the same data folder the last Repository and Pull request are given back, and opening it again gives the Marker, the Understood marks and the Narration as they were left, and adds no Opened event; if the stored Opened, planted by the test, has a Step with the same key and other StepContents, one is added and that Step's mark and Narration are gone; with none, or a Repository that is no longer there, nothing is given back"
  - "While an open is held back in the test, reading the state of the Pull request that is open and every command on it still answer"
  - "When a second open of a Pull request starts before the first is done, or the first is called off, or another Repository is opened, the first one's result is dropped, whichever ends first; an open that fails returns its typed error and leaves the Pull request that was open as it was"
  - "An open of a Repository is dropped if another Repository that began later has opened, a Pull request has begun to open since, or it is called off; one that fails leaves everything as it was, an open that is running too"
  - "A listener is told once after each accepted command, whoever sent it, and never after a refused one"
  - "Two checkouts get two data folders and the same checkout by another path gets the same one; every folder made has mode 0700, and one found with a looser mode is set to it before use; with ORRERY_DATA_FOLDER set, everything is made under the folder it names and nothing elsewhere, and one that is no absolute path is refused"
  - "If the state file can't be used, the Pull request opens with a warning and the Marker moves; setting and clearing Understood and setting Narration return NotKept and change nothing"
  - "Events that can't be read give a warning with their counts at each opening"
security:
  - "Given Narration and source text that hold words written in the test, when any command runs or is refused, then its log line has its name, duration and outcome and none of those words"
  - "Given every command, accepted and refused, when the Repository is compared with its state before, then nothing in it has changed"
  - "Given a link in place of the folder of a Repository, when it is opened, then it is refused and nothing is written behind the link"
tasks:
  - "The data folder"
  - "The service handle, and opening off its lock"
  - "The four Walkthrough commands"
  - "Restart and the last opened"
  - "The listener"
---

## Intent
The window and the Narrator change things only through these commands, so neither holds a rule and both see the same state.

## Interface
A handle that the window's thread and the socket's can share. Commands: open a Repository, open a Pull request, call off an open, move the Marker, set Understood, clear Understood, set Narration. Opening the same Pull request again adds no second Opened event unless its Steps differ in their keys, their order or their `StepContents` (D-49). The module `folder` gives the data folder to the app and to the server for the Narrator (D-52).

## Notes
- Opening takes seconds on a large Repository, so it holds no lock that a read or a command needs. Two that run at once can't give one slot to two Packages (D-89). An open whose result is dropped adds no Opened event.
- The handle takes the time from the clock and hands it to the Core with each command (D-50).
- The listener is what lets the window show Narration as it arrives (APP-0005) without either crate reaching into the other.
- Commands are tried against the service of the fixture, not a stand-in.

## Out of scope
Everything that only reads (SVC-0005). Who may send what (SVC-0004).
