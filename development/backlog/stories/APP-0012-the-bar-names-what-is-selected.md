---
id: APP-0012
context: app
epic: APP
title: The bar above the diff names what is selected on the map
type: shell
wave: 15
branch: story/APP-0012-the-bar-names-what-is-selected
model_tier: mid
paths:
  - "crates/app/src/panels/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [APP-0011]
decisions: [D-61, D-73, D-85, D-95, D-102, D-111, D-112, D-117, D-118]
blocked_by_oq: []
acceptance:
  - "In a Step with several changes, of which not exactly one is shown, the row under the buttons of the bar above the diff names the Function or the File of that Step that is selected on the map: a Function as its own row in the diff does, and a File by its path, in the same letters and colours. A name that is too long loses its start, with … in its place"
  - "If exactly one change is shown, the row names that one, as before, whatever is selected"
  - "With a Package, a Block of another Step or nothing selected, and not exactly one change shown, the row is empty and the accessibility tree has nothing of it. A Step with fewer than two changes has no such row, as before. Nothing below the row moves, whatever it says"
  - "The row changes in the same frame as the lines of the diff, for a click, a key and Return on another Step alike, and stays while you scroll the diff"
  - "A screen reader says the name of the one change that is shown when it changes, as before. The name of what is selected is in the accessibility tree and is not said by itself, since the map says it already"
tasks:
  - "The name in the bar, with its rule"
  - "The design page and the stored images"
---

## Intent
The diff always says whose lines you are looking at. A press on a Function brings its first line to the top, so its own row, with its name and its bar, stands just above the pane. Near the end of the diff, where the first line can't come to the top, nothing on screen names it at all. It is there before Stephen walks #565 at HUMAN-04.

## Interface
None outside `app::panels`. `Panes::show_diff` gets the selected Block already.

## Notes
- Found in the real program with #565 on the way to APP-0011: after a click on `claims_for_routed` neither its name nor its bar was in view.
- `panels/bar.rs` draws the row and has the room for it in every Step with several changes (D-112). `Choice::only_name` has the names of the changes, in the order of the diff.
- The lines outside any function have the id of their File, and a selected File isn't its lines outside. So the path is right for it, and not `calls.rs, outside any function`.
- Next change selects the Block that it shows, so both rules give the same Function there. For lines outside any function the row says so, as before.
- `window.png` and `warning.png` change, since a File is selected from the start.

## Out of scope
A name that follows the line you scroll to. Where the lines of a Function begin near the end of the diff. How the diff changes with an arrow (FU-0097). A Step with one change.
