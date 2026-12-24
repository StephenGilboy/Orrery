---
id: APP-0004
context: app
epic: APP
title: Opening, empty and error states
type: shell
wave: 8
branch: story/APP-0004-opening-and-errors
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/shell/**"
  - crates/app/tests/shell.rs
  - "crates/app/tests/snapshots/shell/**"
depends_on: [APP-0002, APP-0003]
decisions: [D-14, D-44, D-52, D-54]
blocked_by_oq: []
acceptance:
  - "First launch shows Open a repository with one button and nothing else to act on"
  - "Choosing a folder that is not a Repository shows the reason in one sentence and stays on that screen, and so does closing the chooser, with no reason"
  - "Opening a Repository lists the last 30 first-parent Commits from HEAD with titles and numbers, and choosing one opens it; a Repository with no Commit says so"
  - "Typing a commit id, full or short, or # and a number opens that Pull request; one that matches nothing, or more than one, shows the reason and stays on the list"
  - "A Commit with no parent is listed and can't be opened, and one that changes nothing says so, each with the reason"
  - "While a Pull request is opening, the window says which, still answers to keys and can go back to the list, which calls the open off"
  - "The diagnostics panel shows the last run's stage durations and counts and the problems by name, and says so when there has been no run"
  - "A state file that was moved aside is told in one sentence that names where it went, and that can be dismissed"
tasks:
  - "The first screen"
  - "The list and the field"
  - "Waiting and failing"
  - "Diagnostics"
---

## Intent
The app can be used without a terminal, from the first launch to a failure. Every state has words, so you are never left in front of an empty window.

## Interface
The folder chooser is behind a trait, since the system's own dialog can't be opened in a test. The three panes of APP-0002 and APP-0003 are put together here. APP-0006 adds to two of them in its own files meanwhile, and APP-0005 joins that to this window.

## Notes
Tested against answers written in the test. The first real call, the chooser included, is APP-0005 on the Mac mini. The chooser must not start a process: check what the crate does on macOS.

## Out of scope
Opening a pull request that is not merged (open question 5). Opening any two Commits: `git` can compare them, and no screen offers it.
