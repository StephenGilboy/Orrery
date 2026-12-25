---
id: SVC-0001
context: service
epic: SVC
title: Open a Pull request
status: done
type: shell
wave: 4
branch: story/SVC-0001-open-a-pull-request
model_tier: mid
paths:
  - crates/service/Cargo.toml
  - "crates/service/src/open/**"
  - "crates/service/src/fixtures/**"
  - crates/service/src/lib.rs
  - crates/service/tests/open.rs
  - "crates/core/src/change/functions/**"
  - crates/core/src/model/snapshot.rs
  - crates/core/tests/function_changes.rs
depends_on: [GIT-0001, GIT-0002, SVC-0002, CORE-0003, CORE-0005, STO-0002]
decisions: [D-14, D-15, D-25, D-44, D-47, D-48, D-53, D-65, D-81, D-84, D-88, D-89]
blocked_by_oq: []
acceptance:
  - "The summary gives the id, title and number, the message's sections, the problems, and Files and line totals per Kind equal to the written values"
  - "Three Steps come back, and the Hunks of Step 1 are exactly the code File's"
  - "Step 1's two Function changes are one body and one doc only, on the expected names, and Step 2's six are one body, three added and two removed, so the Scene marks eight Functions Blocks"
  - "Opening the same Pull request again parses zero Files"
  - "The slot table is read from the store, handed to the Core and saved again; a Package first seen in a later Pull request does not move the earlier ones"
  - "Each of the stages git, index and core writes one log line with a duration, and the same durations and counts come back with the answer; a stage that fails writes one warning with the reason instead"
  - "NotARepository, UnknownCommit, MissingObject, NoParent and EmptyChange come back as typed errors, EmptyChange with the problems of the Commits, and after each the slot table is as it was"
  - "A state file that was damaged and moved aside comes back as a warning beside a complete answer, at each opening until it is moved away"
  - "A state file that can't be used gives a warning beside a complete answer, with the Packages placed as if no slot was given, and one line in the log"
  - "If another Orrery gives a slot in the meantime, the Scene is laid out again with it"
  - "A File whose Functions one of the two Snapshots lacks has no Function changes, on both its paths if it was renamed, and a problem says why"
security:
  - "Given a Repository, when its Pull request is opened or can't be, then nothing in its folder has changed"
  - "Given a title, a message and Files with words written in the test and a path with a new line, when the Pull request is opened or can't be, then no log line holds one of those words and each is one line"
tasks:
  - "The fixture shaped like #565"
  - "The stages in order"
  - "Slots"
  - "Errors and warnings"
---

## Intent
One call turns a Commit into everything the window and the Narrator show. It only puts the other crates' answers in order and decides nothing.

## Interface
In: the folder of the checkout, a Commit id, and the folder that holds the Repository's two files. Out: the summary, the Steps, the Scene, both Snapshots, the run's numbers and any warnings.

## Notes
The fixture is shaped like #565: one code File with one body change and one doc-only change, five test Files and four Markdown Files, with every total written in the test. The test Files hold Functions too: one with a new body, two renamed, which count as removed and added, and one new (D-47). It sits in `src/fixtures/` behind a feature, like `git`'s, because SVC-0003, SVC-0005, SVC-0004 and APP-0005 open it too. `lib.rs` is listed only to declare it. The message's sections are for Claude, through the `pull_request` tool; the window shows the title only.

## Out of scope
Which Pull request is the open one, and the Walkthrough (SVC-0003).
