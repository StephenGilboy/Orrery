---
id: APP-0032
context: app
epic: APP
title: From a Function in the list or the diff to its map, and back
status: done
type: shell
wave: 27
branch: story/APP-0032-open-a-function-s-map
model_tier: mid
paths:
  - "crates/app/src/touched/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/zoom/**"
  - "crates/app/src/look/**"
  - "crates/app/src/wire/**"
  - "crates/app/examples/zoom.rs"
  - "crates/app/tests/**"
  - "development/design/**"
depends_on: [APP-0031]
decisions: [D-95, D-130, D-150, D-158, D-176, D-181, D-182, D-188, D-189, D-190, D-196, D-199, D-200]
blocked_by_oq: []
acceptance:
  - "Open its map, or Map where the pane is narrow, stands on the row of each Function change in the list and in the diff; pressing it, or M with the focus on the row, puts the map of that Function in the room of the list, with the focus on it, and the diff stays at the same line"
  - "A click elsewhere on the row in the diff folds it as before, and a press that began on the button of one row never opens the map of another"
  - "A Function that only the base has opens with Before, and one that can't be taken apart shows the reason of D-176 on its floor"
  - "Escape on the Function's own floor and What was touched go back to the list, where the Function's row is selected and in view and what was open still is; in a step Escape goes out one floor"
  - "Next change and another Step leave an open map as it is; back in the list the Function of the map is selected, and the mark is at the change that Next change went to"
  - "Zooming out ends where the Function's floor fits the pane, 0 goes there, and no File or group is drawn around it"
  - "The button Map of APP-0031 is gone, and nothing in the window leads to the map of the System any more; it is still drawn by the example zoom and by the tests"
  - "Rows for lines outside functions and notes have no such button, and a File without Function changes has none under it"
  - "A reader hears Open the map of publishing for the button, in the diff Tab reaches it after the arrow of its row, in the list Tab goes from the list to that of the selected row, and the words for the keys name M"
  - "Follow slug begins on this map as on the one before, and going back to the list ends it"
  - "A press on a button that shows what the last command did counts, also before the answer to that command is there"
  - "A row, a heading or a line Not touched that was cut stands whole at the pointer, and for who uses keys a cut row, with the heading of its folder, stands whole beside the selected row"
tasks:
  - "The button and the key"
  - "The map of one Function, and the way back"
  - "The big map leaves the window"
---

## Intent
From a Function that you read about, one press shows how it works inside, and one press brings you back to where you were.

## Interface
`Zoom` as APP-0023 leaves it, opened at one Function, without a move from the System.

## Notes
- Stephen agreed to taking the big map out of the review window (D-189).
- The row above the map begins with `What was touched`, in place of the System, the group and the File.
- It shares `panels` with APP-0033, so the two aren't built at the same time (D-41).
- The map's code for the System, groups and Files stays for a tour of a codebase that an agent leads. That is the milestone of the Tours.

## Out of scope
Going from a call into the Function it calls. A search. A button on a note.
