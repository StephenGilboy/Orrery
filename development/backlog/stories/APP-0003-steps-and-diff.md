---
id: APP-0003
context: app
epic: APP
title: Step list, Narration and diff
type: shell
wave: 7
branch: story/APP-0003-steps-and-diff
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/panels/**"
  - crates/app/tests/panels.rs
  - "crates/app/tests/snapshots/panels/**"
depends_on: [APP-0002, SVC-0005]
decisions: [D-07, D-15, D-28, D-44, D-54, D-56]
blocked_by_oq: []
acceptance:
  - "The two panes at 1440 by 900 match the stored image, the number of problems shown beside the totals, and the reviewer has compared it with development/design/pull-request-view.md"
  - "With the focus on the steps or the diff, Right moves to Step 2 of 3, read from the accessibility tree, and Left moves back; at either end nothing happens. With it on the diff, Up, Down, Page Up and Page Down scroll it"
  - "Understood sends the command and shows progress 1 of 3, and again clears it"
  - "Each diff line starts with a plus, a minus or a space as text; one too long for the pane, such as 929 characters, wraps in full with the sign on its first row only; a File with no Hunks says why in words"
  - "A Step with no Narration shows No explanation yet and the message of D-56 with a button that copies it; Narration carries a visible generated label"
  - "Every control has an accessible name and can be reached by keyboard alone"
security:
  - "Given Narration that holds markup, a link and control characters, when it is shown, then it is plain text and nothing in it can be activated"
  - "Given any Narration on a Step, when the Step is shown, then its diff lines and its list of Files are the same as with none"
tasks:
  - "The step list and its buttons"
  - "The diff"
  - "Narration"
---

## Intent
A Step can be read, explained and marked Understood in one place. Generated text is never taken for the diff, and never changes it.

## Interface
In: the answers of SVC-0005. Out: the commands of SVC-0003, through a trait that a test can stand in for.

## Notes
Tested against answers written in the test; the first real call is APP-0005. The query is asked with nothing hidden and three lines of context; APP-0006 adds the choice, above and between the Files, so leave the place where a File's path stands easy to add to. A command that is refused shows its reason in one line and changes nothing on screen. At trust boundary B5.

## Out of scope
The map (APP-0002). Hiding changes and showing the whole File (APP-0006). Asking Claude from the window.
