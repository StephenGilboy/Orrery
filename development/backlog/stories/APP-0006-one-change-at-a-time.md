---
id: APP-0006
context: app
epic: APP
title: Read one change at a time
type: shell
wave: 8
branch: story/APP-0006-one-change-at-a-time
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/look/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/strata/**"
  - crates/app/tests/one_change.rs
  - "crates/app/tests/snapshots/one_change/**"
depends_on: [APP-0002, APP-0003]
decisions: [D-11, D-15, D-28, D-54, D-70, D-71, D-73]
blocked_by_oq: []
acceptance:
  - "The map and the diff side by side, with claims_for_call hidden and claims_for_routed shown, match the stored image, and the reviewer has compared it with development/design/one-change-at-a-time.png"
  - "Under each File's path stand its changes, each with a checkbox, its full name, what happened to it in words and its lines; the lines outside every Function are Outside any function, or All of this file if no Function of it changed; a File with no Hunks and no Function change has no checkbox; in a Step with fewer than two changes there is only Whole file, and Space on the map does nothing"
  - "Clearing a checkbox, or Space on that Functions Block with the focus on the map, hides the change in both panes, and the same again shows it; Space on a Block of another Step, a File or a Package does nothing"
  - "A hidden Functions Block keeps its place and height, has the word hidden on a line of its own and in the accessibility tree, and can be told from every other state in a greyscale image"
  - "With all eight changes of a Step shown, Next change shows only the first, again only the second, and at the eighth nothing happens; Previous change starts at the eighth and goes the other way; with three of the eight shown, each starts over; the diff moves to the first line of the change shown, or to its File's path if it has no line"
  - "The bar says Showing 1 of 2 changes, or Showing all 2 changes, and stays in view while the diff scrolls; with every change hidden it says Showing 0 of 2 changes, each File keeps its path and checkboxes, and Show all brings everything back"
  - "Whole file scrolls from the first line of the File to the last; turning it on or off, or hiding a change above, leaves the line at the top of the pane where it was if it is still shown; in a File of 20,000 lines only the rows in view are laid out, counted in the test"
  - "Going to another Step, by key or by a Marker move that arrives from outside, and opening a Pull request show every change and leave Whole file as it was; new Narration or an Understood mark on the same Step changes nothing in either pane"
tasks:
  - "What is hidden, held once for both panes"
  - "The bar and the checkboxes"
  - "The map"
  - "Whole file, and keeping your place"
---

## Intent
You can read a single change at a time, in the diff and on the map, and scroll through the whole File around it. You can always see that something is hidden, so you never take a part for the whole.

## Interface
In: the diff query of SVC-0005, asked again with the ids that are hidden and with Whole file on or off. Out: nothing. No command is sent and nothing is stored.

## Notes
- Stephen asked for this on seeing the map of #565, before there was an app. D-73 has the rules and `development/design/one-change-at-a-time.png` a mock-up, in which the changes are real and the two panes are drawn by hand.
- Tab reaches the bar first and then the checkboxes, and Space presses them. The focus stays on Next change after a press, so pressing Space again and again walks the changes, and Up, Down, Page Up and Page Down still scroll the diff.
- A line wraps, so the height of all rows has to be known without laying them out. In a fixed-width font it can be counted.
- An answer that comes back after the choice has changed again is dropped.
- Tested with both views in one window that the test puts together, against answers written in the test. APP-0004 builds the real window meanwhile, and the first real call is APP-0005.

## Out of scope
Marking a single change Understood: marks belong to Steps (D-49). Hiding Files or Packages. A key that jumps to the next change without the button.
