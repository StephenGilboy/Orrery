---
id: SVC-0005
context: service
epic: SVC
title: Queries
status: done
type: shell
wave: 6
branch: story/SVC-0005-queries
model_tier: mid
paths:
  - crates/service/Cargo.toml
  - "crates/service/src/api/queries/**"
  - crates/service/src/api/mod.rs
  - crates/service/src/api/commands/mod.rs
  - crates/service/tests/queries.rs
  - "crates/git/src/commits/**"
  - crates/git/tests/commits.rs
  - "crates/core/src/change/lines/**"
  - crates/core/tests/diff_lines.rs
depends_on: [SVC-0003, CORE-0009]
decisions: [D-10, D-11, D-15, D-40, D-44, D-52, D-53, D-65, D-73, D-74, D-78, D-92, D-94]
blocked_by_oq: []
acceptance:
  - "Commits are listed 30 at a time, newest first, with titles and numbers, for the Repository that is open; a Repository with no Commit gives an empty list"
  - "Finding a Commit by full id, short id or number returns it, or the typed error from git; a # with anything else after it than a number as D-78 has it is refused with NotANumber, and with no Repository open listing and finding both return NoRepository"
  - "A Commit with a message of hundreds of megabytes is listed with its title and number, and only the first 2,000,000 bytes of the message are made text"
  - "The state query gives the summary, the Steps with their numbers, the Marker, progress and Narration, equal to the written values"
  - "The diff query for a Step returns, for each of its Files, the changes and the lines CORE-0009 gives for the blobs of base and head, with the changes hidden that the caller names and three lines of context or the whole File as it asks, and the reason in place of lines for a File with no Hunks, or for the first one that would take the answer over its limit and those after it; a hidden id that is no change of the Step returns UnknownChange"
  - "The source query returns a Function's text from the base or the head, its doc comment included, and a Function that this side doesn't have is refused with UnknownFunction"
  - "The Scene query returns the Scene and, for each Files Block, the number of the Step that holds it"
  - "The diagnostics query returns the stage durations and counts of the last opening that succeeded, equal to the log lines, and its problems, also after another Repository has opened, and none before the first"
  - "A query for a Step that does not exist returns UnknownStep, and with no Pull request open the diff and the source return NotOpen, and the state and the Scene give none; while another open is held back, each query on the open Pull request answers"
security:
  - "Given a Function or a path that is in neither Snapshot, when its source is asked for, then it is refused, though a File of that name is in the checkout"
  - "Given a Step whose lines would take more than the limit, when its diff is asked for, then the first File over it and those after it come with their changes and no lines"
  - "Given every query, answered and refused, when the Repository is compared with its state before, then nothing in it has changed, and no log line holds source text"
tasks:
  - "History and finding"
  - "State, Scene, diagnostics and source"
  - "The diff of a Step"
---

## Intent
The window and the Narrator read the same answers from the same place, so what Claude explains is what you are looking at.

## Interface
Every answer about a Pull request carries its id (D-53). What is hidden comes with each diff query and is kept nowhere: a query that names nothing hides nothing (D-73).

## Notes
- The state query is `pull_request()`, which SVC-0003 built.
- A File whose changes are all hidden has no lines to give, so it comes with none before or after the limit was reached.
- Three pull requests, as the plan has them.

Split from the draft of SVC-0003, which had eight lines covering commands and eight different queries. The app's stories are tested against answers of these types written by hand, and the first real call from the window is APP-0005.

## Out of scope
Anything that changes state (SVC-0003).
