---
id: APP-0003
context: app
epic: APP
title: Step list, Narration and diff
status: done
type: shell
wave: 7
branch: story/APP-0003-steps-and-diff
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/panels/**"
  - crates/app/tests/panels.rs
  - "crates/app/tests/panels/**"
  - "crates/app/tests/snapshots/panels/**"
  - "crates/app/src/look/**"
  - crates/app/src/strata/mod.rs
  - crates/app/src/strata/marks.rs
  - development/design/pull-request-view.md
depends_on: [APP-0002, SVC-0005]
decisions: [D-07, D-15, D-28, D-44, D-54, D-56, D-85, D-95]
blocked_by_oq: []
acceptance:
  - "The two panes at 1440 by 900 match the stored image, the number of problems shown beside the totals, and the reviewer has compared it with development/design/pull-request-view.md"
  - "With the focus on the steps or the diff, Right moves to Step 2 of 3, read from the accessibility tree, and Left moves back; at either end nothing happens. With it on the diff, Up, Down, Page Up and Page Down scroll it; with it anywhere in the steps pane, they scroll that"
  - "Understood sends the command and shows progress 1 of 3, and again clears it"
  - "Each diff line starts with a plus, a minus or a space as text; one too long for the pane, such as 929 characters, wraps in full with the sign on its first row only; a File with no Hunks says why in words"
  - "A Step with no Narration shows No explanation yet and the message of D-56 with a button that copies it; Narration carries a visible generated label"
  - "Every control has an accessible name and can be reached by keyboard alone"
  - "A File without lines says why, in the words of the design page, for each of the eight reasons; until the diff is there the pane says Reading the diff, and one that can't be read says why"
  - "Until a command is answered no other is sent, and an answer about another Pull request or Step changes nothing"
  - "In a Step of 20,000 lines only those in view are laid out, and one with more letters than the window's limit has words in place of the Files that don't fit"
security:
  - "Given Narration that holds markup, a link and control characters, when it is shown, then it is plain text and nothing in it can be activated"
  - "Given any Narration on a Step, when the Step is shown, then its diff lines and its list of Files are the same as with none"
  - "Given a diff line, a path, a title or a Package name with a character that can't be seen, that turns text around or that the fonts can't draw, when it is drawn, then its number stands in its place, with a look that the same letters in the text don't have. Two things are left out on purpose: a tab is four spaces, and in a File whose lines all end the Windows way the carriage returns aren't shown"
  - "Given any new state, whatever it holds, when it arrives, then the panes send no command"
tasks:
  - "The step list and its buttons"
  - "The diff"
  - "Narration"
---

## Intent
A Step can be read, explained and marked Understood in one place. Generated text is never taken for the diff, and never changes it.

## Interface
In: the answers of SVC-0005. Out: the commands of SVC-0003 and the diff query, through a trait that a test can stand in for. Neither waits: the answers come back to the panes later, and one call alone brings a new state.

## Notes
Tested against answers written in the test; the first real call is APP-0005. The query is asked with nothing hidden and three lines of context; APP-0006 adds the choice, above and between the Files, so leave the place where a File's path stands easy to add to. A command that is refused shows its reason in one line and changes nothing on screen. At trust boundary B5.

## Out of scope
The map (APP-0002). Hiding changes and showing the whole File (APP-0006). Asking Claude from the window.
