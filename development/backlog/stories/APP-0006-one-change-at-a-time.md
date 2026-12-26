---
id: APP-0006
context: app
epic: APP
title: Read one change at a time
status: done
type: shell
wave: 9
branch: story/APP-0006-one-change-at-a-time
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/look/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/strata/**"
  - "crates/app/src/shell/**"
  - "crates/app/tests/**"
  - crates/service/src/api/mod.rs
  - development/design/pull-request-view.md
depends_on: [APP-0004, APP-0007]
decisions: [D-11, D-15, D-28, D-54, D-61, D-70, D-71, D-73, D-94, D-95, D-97, D-102]
blocked_by_oq: []
acceptance:
  - "The map and the diff side by side, with claims_for_call hidden and claims_for_routed shown, match the stored image, and the reviewer has compared it with development/design/one-change-at-a-time.png"
  - "Under each File's path stand its changes, each with a checkbox, its full name, what happened to it in the words of development/design/pull-request-view.md and its lines, for example claims_for_routed, body changed, +3 −8; the lines outside every Function are Outside any function, or All of this file if no Function of it changed, with their lines alone; a File with no Hunks and no Function change has no checkbox; in a Step with fewer than two changes the bar has only Whole file, a change stands under its path without a checkbox, and Space on the map does nothing"
  - "Clearing a checkbox, or Space on that Functions Block with the focus on the map, hides the change in both panes, and the same again shows it; Space on a Block of another Step, a File or a Package does nothing"
  - "A hidden Functions Block keeps its place and height, has the word hidden on a line of its own and in the accessibility tree, a removed one the words removed, hidden on that one line and still no fill, and each can be told from every other state in a greyscale image"
  - "With all eight changes of a Step shown, Next change shows only the first, again only the second, and at the eighth nothing happens; Previous change starts at the eighth and goes the other way; with three of the eight shown, each starts over; the diff moves to the first line of the change shown, or to its File's path if it has no line, or as near to it as the pane scrolls"
  - "The bar says Showing 1 of 2 changes, or Showing all 2 changes, and stays in view while the diff scrolls; with every change hidden it says Showing 0 of 2 changes, each File keeps its path and checkboxes, and Show all brings everything back; until the lines of a new choice are there it says Reading the diff, and an answer to an earlier choice changes nothing"
  - "Whole file scrolls from the first line of the File to the last; turning it on or off, or hiding a change above, leaves the line at the top of the pane where it was, or brings the next line of that File that is still shown there, else its last, else its path, or as near to it as the pane scrolls; Whole file on, off and on again without scrolling leads back to the same line; in a File of 20,000 lines only the diff lines in view are laid out, counted in the test, while every checkbox of the Step is in the accessibility tree"
  - "Going to another Step, by key or by a Marker move that arrives from outside, and opening a Pull request show every change and leave Whole file as it was; new Narration or an Understood mark on the same Step changes nothing in either pane"
  - "Below the map the name of the Plate stands before the name of the selected Block, and stays when that is cut"
tasks:
  - "What is hidden, held once for both panes"
  - "The bar and the checkboxes"
  - "The map"
  - "Whole file, and keeping your place"
---

## Intent
You can read a single change at a time, in the diff and on the map, and scroll through the whole File around it. You can always see that something is hidden, so you never take a part for the whole.

## Interface
In: the diff query of SVC-0005, asked again with the ids that are hidden and with Whole file on or off; the answer comes back with what was asked. Out: nothing. No command is sent and nothing is stored.

## Notes
- Stephen asked for this on seeing the map of #565, before there was an app. D-73 has the rules and `development/design/one-change-at-a-time.png` a mock-up, in which the changes are real and the two panes are drawn by hand.
- Tab reaches the bar first and then the checkboxes, scrolling to one that is out of view, and Space presses them. The focus stays on Next change after a press, so pressing Space again and again walks the changes, and Up, Down, Page Up and Page Down still scroll the diff.
- A line wraps, so the height of all rows has to be known without laying them out. In a fixed-width font it can be counted.
- An answer that comes back after the choice has changed again is dropped.
- The full name of a Function comes from its Function change, which the change holds: the window takes no id apart (D-68).
- It changes the panes that APP-0002, APP-0003 and APP-0004 drew, so their stored images change with it. The notes say which did and why.
- Tested against answers written in the test. The first real call is APP-0005.

## Out of scope
Marking a single change Understood: marks belong to Steps (D-49). Hiding Files or Packages. A key that jumps to the next change without the button.
