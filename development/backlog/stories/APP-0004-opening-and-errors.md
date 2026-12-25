---
id: APP-0004
context: app
epic: APP
title: Opening, empty and error states
status: done
type: shell
wave: 8
branch: story/APP-0004-opening-and-errors
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/shell/**"
  - crates/app/src/panels/mod.rs
  - crates/app/src/panels/draw.rs
  - crates/app/src/panels/letters.rs
  - crates/app/src/panels/scroll.rs
  - crates/app/src/panels/steps.rs
  - crates/app/src/panels/words.rs
  - crates/app/tests/shell.rs
  - "crates/app/tests/shell/**"
  - "crates/app/tests/snapshots/shell/**"
  - crates/app/tests/panels.rs
  - "crates/app/tests/panels/**"
  - crates/core/src/model/problem.rs
  - development/design/pull-request-view.md
depends_on: [APP-0002, APP-0003]
decisions: [D-14, D-44, D-52, D-54, D-78, D-89, D-92, D-94, D-95, D-97, D-98]
blocked_by_oq: []
acceptance:
  - "First launch shows Open a repository with one button and nothing else to act on"
  - "Choosing a folder that is not a Repository shows the reason in one sentence and stays on that screen, and so does closing the chooser, with no reason"
  - "Opening a Repository lists the last 30 first-parent Commits from HEAD with titles and numbers, and choosing one opens it; a Repository with no Commit says so, and one whose Commits can't be listed says why, and that one can still be opened by its id"
  - "Typing a commit id, full or short, or # and a number opens that Pull request; one that matches nothing, or more than one, shows the reason and stays on the list, also when the search was cut short"
  - "A Commit with no parent is listed, and choosing it leads back to the list; so do one that changes nothing and one that is over 2 MB by itself, each with the reason"
  - "While a Pull request is opening, the window says which, still answers to keys and can go back to the list, which calls the open off"
  - "The Pull request shows the bar and the three panes of the design page; the map follows the Marker, and a new Narration leaves its selection alone"
  - "A failure, a list or a found Commit that is no longer waited for changes nothing; a Repository or a Pull request that opened all the same is what the window goes on with, unless a newer one opened"
security:
  - "Given a title, a path, a problem or a reason with a character that can't be seen or that turns text around, when it is shown on any screen, then its number stands in its place"
  - "Given a title of 1,000 letters or a reason with a path of 4,000, when it is shown, then nothing leaves its row or covers a button"
tasks:
  - "The first screen"
  - "The list and the field"
  - "Waiting and failing"
  - "The window with its three panes"
---

## Intent
The app can be used without a terminal, from the first launch to a failure. Every state has words, so you are never left in front of an empty window.

## Interface
The folder chooser is behind a trait, since the system's own dialog can't be opened in a test. The three panes of APP-0002 and APP-0003 are put together here.

## Notes
Tested against answers written in the test. The first real call, the chooser included, is APP-0005 on the Mac mini. The chooser must not start a process: check what the crate does on macOS.

## Out of scope
Opening a pull request that is not merged (open question 5). Opening any two Commits: `git` can compare them, and no screen offers it. Warnings about the state file, and the diagnostics panel (APP-0008).
