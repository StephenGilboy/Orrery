---
id: APP-0010
context: app
epic: APP
title: The map and the diff lead to each other
type: shell
wave: 13
branch: story/APP-0010-map-and-diff-together
model_tier: mid
paths:
  - "crates/app/src/strata/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/look/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [APP-0009]
decisions: [D-54, D-61, D-73, D-85, D-86, D-102, D-106, D-108, D-111, D-112]
blocked_by_oq: []
acceptance:
  - "In #565 at Step 1 the Blocks of counterpoint, of its one File and of claims_for_routed and claims_for_call have the number 1 on their corner and the filled look of a change. At Step 2 the same four have no number, the top of an untouched Block and still the outline of a change, and every Block of the tests has the number 2"
  - "claims_for_call has the word comment above its name and an outline 1.5 wide, and claims_for_routed neither. Where name and word don't fit together the name stands alone, and the words below the map say doc comment changed at any size"
  - "Drawn in shades of grey, these five Functions differ from each other by a word, a number or the style of a line: one whose body changed, one with only its comment changed and one that is hidden, all of the current Step, and one of another Step and a removed one. In the accessibility tree and below the map each has its state, and in this step after that if it is, such as body changed, hidden, in this step"
  - "Selecting a Function of the current Step, by click or by key, brings its first line to the top of the diff as Next change does, and a File of the Step its path. That change's row has a bar at its left and is told as selected. The focus stays on the map, nothing is hidden or shown, and for a hidden change it is its row that comes to the top"
  - "Selecting a Package, or a Block of another Step, leaves the diff as it is. Return or a double click on a Function or a File of another Step moves the Marker there; the Block stays selected and its lines come to the top once they are there. On a Package, and on a Block of the current Step, Return does nothing that selecting didn't"
  - "Next change and Previous change select the Block of the change they go to, or the File's for lines outside any function; the camera moves only as far as it must to have it in the pane, and the focus stays on the button. A press on a checkbox and Space on the map change no selection"
  - "Of several Blocks selected while the diff is being read, only the last counts, and scrolling by hand meanwhile calls it off. If the Marker is moved by anyone else, the selection goes to the first File of the Step unless it is in that Step already, and the diff starts at its top. A Step with no Function, and a File with no line to show, bring the File's path to the top"
  - "The legend says code changed, in this step and code changed, in another step beside the other four; what doesn't fit in one row goes on in the next, and nothing of it is cut in a pane 280 wide"
tasks:
  - "The looks: the Step's number on all three Plates, filled or not, the word comment, the legend"
  - "From the map to the diff, with the mark on the row"
  - "From the diff to the map, and Return on a Function"
  - "The design page and the stored images"
---

## Intent
You see on the map where the code you are reading belongs, and get from a Block to its lines with one press. Today the two panes stand beside each other and you match them by reading names. That link is what the mental picture is made of, so it is there before you walk #565 at HUMAN-04.

## Interface
`Strata::select(&BlockId)`, and `CurrentStep` tells whether a Block belongs to the Step by its parents (D-61). The diff pane has one way to go to a change, which `Next change` and the map both use.

## Notes
- The test of the window at a9adaaa found that a click on a Function changes nothing in the diff, that `Next change` changes nothing on the map, that the map looks the same in every Step but for a number on its Files, and that `claims_for_call`, of which only the comment changed, looks like `claims_for_routed`, whose body did.
- D-111 has the rule and why it doesn't mix with hiding. Hidden means that you left a change out; in another Step means that you aren't there.
- Every Function on the map is one that changed, so none of them is untouched.
- What needs no change in the Core: a Function's state has `FunctionEdit::DocOnly`, and its parent is its File.
- `Panes` has `target` for the change to go to, with `Kept` for the line at the top. The window draws the steps, then the map, then the diff, so a press in the diff reaches the map one frame later.
- Selecting goes with the arrow keys too, and each press can scroll the diff. It asks for no new diff, since nothing is hidden or shown.
- The outline of a comment's change is one more width for the rule of D-112: it narrows before the name goes.
- 280 is what the map has in the smallest window, 820 wide (`places` in `shell/window.rs`). The legend has a fixed height today, `ABOVE`; with more rows the map gets less.
- The guess is three pull requests, one for each of the first three tasks.

## Out of scope
Lines between a Block and what it breaks into (FU-0004). A comment inside a body, which counts as a change of the body. What a Function reaches (1b). The order of the changes in the diff.
