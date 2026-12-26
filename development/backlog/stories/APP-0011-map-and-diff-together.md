---
id: APP-0011
context: app
epic: APP
title: The map and the diff lead to each other
status: done
type: shell
wave: 14
branch: story/APP-0011-map-and-diff-together
model_tier: mid
paths:
  - "crates/app/src/strata/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [APP-0010]
decisions: [D-54, D-61, D-73, D-85, D-86, D-102, D-106, D-108, D-111, D-112, D-117]
blocked_by_oq: []
acceptance:
  - "Selecting a shown Function of the current Step, by click or by key, brings its first line to the top of the diff, as near as the pane scrolls; a hidden one, or one without a line, brings its own row to the top; a File brings its path. The focus stays on the map, and nothing is hidden or shown"
  - "While the Block is selected its row in the diff, or for a File its path, has a bar 3 wide at its left, and its words in the accessibility tree end with selected on the map, whether it is a checkbox, a name without one or a path. With no Block of the Step's Files or Functions selected no row has it"
  - "Selecting a Package, or a Block of another Step, leaves the diff where it is. After scrolling away, Return on the selected Function or File of the current Step, or a click on it, brings its lines back. Return on a Package does nothing"
  - "Return or a double click on a Function or a File of another Step moves the Marker there. The Block stays selected, the focus stays on the map, and its lines come to the top once the diff is read. If you select another File or Function of that Step before the Marker moves, that one counts. Anything else you select meanwhile doesn't, and the Block is selected again when the Marker arrives"
  - "If that move is refused, or is dropped because another command waits, the Marker and the diff stay, and a later move doesn't bring those lines to the top. The same holds if the window shows the Marker on a third Step first, also if your move is carried out after that: the diff starts at its top then. If the diff can't be read, Try again leads to the lines"
  - "Next change and Previous change select the Block of the change they go to, or the File's for lines outside any function, whose first line is then at the top and not the path. The camera moves only as far as it must, and the focus stays on the button. Where they go depends on what is shown and not on what is selected. A checkbox and Space on the map change no selection"
  - "When anyone moves the Marker, the selection stays if it is on a File or a Function of the new Step; otherwise, and from a Package, it goes to the Step's first File, the first in the diff, unless you moved the Marker from the map. Unless you moved it from the map, the diff starts at its top"
  - "Of several Blocks selected while the diff is being read, the last one of the current Step counts, and scrolling the diff by hand meanwhile, with the wheel, a key or the scroll bar, calls it off. So does a checkbox or Show all, and Next change or Previous change goes to its own place. Space on the map, Whole file and Try again don't"
tasks:
  - "From the map to the diff, with the mark on the row"
  - "Return on another Step, what happens when the move fails, and from the diff to the map"
  - "The design page and the stored images"
---

## Intent
You get from a Block to its lines with one press, and from a change in the diff to its Block. Today the two panes stand beside each other, and you match them by reading names. It is there before you walk #565 at HUMAN-04.

## Interface
`Strata::select(&BlockId)` for the way from the diff. `Pressed::selected`, `Panes::select` and `Panes::go_to` for the way from the map. `Panes::show_diff` takes the selected Block and gives the one of the change that you went to. The diff pane goes to one of three places: a File's path, a change's row, or the first line of a change.

## Notes
- The test of the window at a9adaaa found that a click on a Function changes nothing in the diff, and `Next change` nothing on the map.
- The lines outside any function have the id of their File (D-73), so one id stands for two places: the path when you select the File, and the first of those lines when `Next change` goes there. `target` and `Rows::first_of` know only the second, and give the path for a hidden change. A selection that `Next change` made must not scroll again.
- Today a target scrolls only when there are new rows. Selecting makes none, and asks for no new diff.
- The place that you went to is remembered until you scroll, as after `Next change` (D-102, D-108).
- `Panes::send` drops a command while another one waits, and `Panes::update` forgets the target when the Marker moves. An answer can come before the state that it led to, or after it.
- The window draws the steps, then the map, then the diff, so a press in the diff reaches the map one frame later.
- Two pull requests, along the first two tasks.

## Out of scope
What the map looks like (APP-0010). The order of the changes in the diff (FU-0088). A `Next change` that goes on from the selected one.
