---
id: APP-0005
context: app
epic: APP
title: The running app
type: shell
wave: 11
branch: story/APP-0005-running-app
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - crates/app/src/main.rs
  - "crates/app/src/wire/**"
  - "crates/app/src/shell/**"
  - crates/app/src/panels/mod.rs
  - crates/app/src/panels/steps.rs
  - crates/app/tests/panels.rs
  - crates/app/tests/walkthrough.rs
  - run.sh
depends_on: [APP-0006, APP-0008, SVC-0004, SVC-0006]
decisions: [D-18, D-22, D-32, D-43, D-52, D-54, D-73, D-92, D-97, D-101]
blocked_by_oq: []
acceptance:
  - "run.sh builds the app and the server for the Narrator and starts the app natively on macOS on Apple Silicon; before it builds, it names everything that is missing, such as the Rust toolchain"
  - "The app starts the socket of SVC-0004 and stops it on exit, leaving no socket file of its own; if the socket can't be used, the app still runs and says that Claude can't connect"
  - "Return on a Files Block moves the Marker to that File's Step, on the map and in the step list"
  - "When Narration or a Marker move arrives over the socket, the window shows it without a restart and without a key pressed"
  - "The last Repository and Pull request reopen on the next launch"
  - "A test with no display opens the fixture Repository through the real service, walks its three Steps and marks each Understood"
  - "In the same test, a change hidden on the map is gone from the diff, and Show all brings it back"
  - "The service's work is off the window's thread: with an open held back in the test, the window still draws and answers; and what the window asks for, openings and call offs, starts in the service in that order"
  - "Understood marks, or clears, the Step that was on screen when you pressed: if the Marker moves between the last drawing and the press, or while the mouse button is held, no Step is marked or cleared, whether you press by mouse, by key or through the accessibility tree (FU-0074)"
tasks:
  - "Wire the service"
  - "The socket and the listener"
  - "run.sh"
  - "The run on the Mac mini"
---

## Intent
The window meets the real service, and one command starts it on Stephen's Mac. After this there is something to walk.

## Interface
`run.sh`, from the root of the repository. The app's log lines go to standard error, so they show in the terminal that ran it.

## Notes
- Until here the window was tested against written answers. This story is the first real call for APP-0002, APP-0003, APP-0004, APP-0006 and APP-0008.
- The builder runs it on the Mac mini from the pushed branch, opens Polyphony at #565 and puts a screenshot and the times in the notes, before HUMAN-03 (D-43). Which checkout of Polyphony to use there is asked first if there is none.
- One thread takes the window's asks in turn, calls off and starts each opening (SVC-0006, FU-0068), and another one runs it, because an opening can block for good. The start can wait for the disk for up to five seconds, so the window's own thread can't do it.
- Reopening the last Pull request without the list in between, and Return on a Files Block, which `Strata::show` gives back and the shell passes over, both need `crates/app/src/shell`.
- `run.sh` is a script beside the workspace, so the process ban does not cover it.

## Out of scope
The server against the running app (MCP-0003). Connecting Claude (HUMAN-03). A signed app to hand to someone else (open question 9).
