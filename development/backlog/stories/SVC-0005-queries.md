---
id: SVC-0005
context: service
epic: SVC
title: Queries
type: shell
wave: 6
branch: story/SVC-0005-queries
model_tier: mid
paths:
  - crates/service/Cargo.toml
  - "crates/service/src/api/queries/**"
  - crates/service/tests/queries.rs
depends_on: [SVC-0003, CORE-0009]
decisions: [D-11, D-15, D-40, D-44, D-52, D-53, D-65, D-73]
blocked_by_oq: []
acceptance:
  - "Commits are listed 30 at a time, newest first, with titles and numbers, for the Repository that is open"
  - "Finding a Commit by full id, short id or number returns it, or the typed error from git"
  - "The state query gives the summary, the Steps with their numbers, the Marker, progress and Narration, equal to the written values"
  - "The diff query for a Step returns, for each of its Files, the changes and the lines CORE-0009 gives for the blobs of base and head, with the changes hidden that the caller names and three lines of context or the whole File as it asks, and the reason in place of lines for a File with no Hunks; a hidden id that is no change of the Step returns UnknownChange"
  - "The source query returns a Function's text from the base or the head, its doc comment included, and a Function in neither Snapshot is refused with UnknownFunction"
  - "The Scene query returns the Scene and, for each Files Block, the number of the Step that holds it"
  - "The diagnostics query returns the last run's stage durations and counts, equal to the log lines, and none before the first run"
  - "A query for a Step that does not exist returns UnknownStep, and one that needs a Pull request when none is open returns NotOpen; while another open is held back, each query on the open Pull request answers"
tasks:
  - "History and finding"
  - "State and Scene"
  - "Diff and source"
  - "Diagnostics"
---

## Intent
The window and the Narrator read the same answers from the same place, so what Claude explains is what you are looking at.

## Interface
Every answer about a Pull request carries its id (D-53). What is hidden comes with each diff query and is kept nowhere: a query that names nothing hides nothing (D-73).

## Notes
Split from the draft of SVC-0003, which had eight lines covering commands and eight different queries. The app's stories are tested against answers of these types written by hand, and the first real call from the window is APP-0005.

## Out of scope
Anything that changes state (SVC-0003).
