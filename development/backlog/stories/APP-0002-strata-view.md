---
id: APP-0002
context: app
epic: APP
title: The Strata view
status: done
type: shell
wave: 4
branch: story/APP-0002-strata-view
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/look/**"
  - "crates/app/assets/fonts/**"
  - "crates/app/src/strata/**"
  - crates/app/tests/strata.rs
  - "crates/app/tests/scenes/**"
  - "crates/app/tests/snapshots/strata/**"
  - crates/service/src/lib.rs
  - development/design/pull-request-view.md
  - development/backlog/stories/APP-0006-one-change-at-a-time.md
  - development/backlog/stories/APP-0007-turn-and-zoom.md
  - development/backlog/epics/APP.md
depends_on: [APP-0001, CORE-0008]
decisions: [D-01, D-11, D-25, D-28, D-51, D-54, D-61, D-65, D-70, D-71, D-85]
blocked_by_oq: []
acceptance:
  - "The view of a Scene fixture shaped like #565, its 33 Packages and eight Functions included, matches the stored image, and the reviewer has compared that image with development/design/pull-request-view.md"
  - "Every Block is in the accessibility tree, in the group of its Plate, with its full name and state in the words of development/design/pull-request-view.md, for example claims_for_routed, body changed, or counterpoint, changed: code, and the selected one shows both in full below the map; with nothing selected the text there and in the tree is Nothing is selected; each Files Block of the current Step shows the Step's number and says in this step"
  - "With the focus on the map, the selection starts on the first Files Block of the current Step; arrow keys move it to the next Block in that direction and stop at the edge, and Page Up and Page Down move it to the Plate above or below, past one with no Block; when the Marker moves, the selection goes to the first Files Block of the new Step, unless it is on one of that Step's already"
  - "The first camera has every Block in the pane, and in the fixture no sheet covers a Block of the next; with twelve rows of Files none does either; the first also holds with 400 Files, and in a narrow and a flat pane"
  - "Changed, removed, tests, paper trail and untouched Blocks differ by outline or word as well as by colour, checked in a greyscale image"
  - "The sheets drawn are the ones the Scene lists, by their names: a Scene that lists three and holds no Block draws three empty sheets, one that lists two draws two, and a Scene of 300 Blocks draws; a Plate with no Block says NONE after its name, and in the tree, for example, Functions: none"
  - "A removed Block says removed on a line of its own above its name, also with a name on two lines, on every Plate; a label that does not fit its Block at the smallest size is left out"
  - "Return and a double click give the id of the selected Block, once; a click only selects; Space does nothing; with nothing selected none gives anything"
security:
  - "Given a name with a line break, U+202E or U+200B, when its Block is drawn, selected and read from the accessibility tree, then the mark is shown as a sign or its number, adds no line and turns no text"
tasks:
  - "Fonts and colours"
  - "Draw sheets and Blocks"
  - "Labels and states"
  - "The first camera"
  - "The selection"
  - "The accessibility tree"
---

## Intent
You see at a glance where a change sits in the whole. The map works from the keyboard and can be read without seeing it.

## Interface
In: a `Scene`, the Marker's Step and which Files Blocks it holds. Out: which Block is selected and which was activated.

## Notes
The module `look` holds the one table of colours and sizes and the three fonts of the design page, with their licence files beside them; APP-0003 and APP-0004 use it. Tested against a Scene fixture, with no service; the first real one is APP-0005. The view works out nothing about the change: a missing fact goes into the Scene. It takes the Plates from the Scene and does not assume there are three, and it names the selected Block by its id (D-61). Opening another Pull request starts the selection again, as the third line says. APP-0001 passed (D-71), and D-70 is the arrangement to draw: `development/design/ui-spike-map-better.png` shows it, with the first camera 50 degrees up and 5 to the side. When a Scene has so many rows that one sheet would come in front of another, the camera starts farther back. On a Functions Block “removed” stands on a line of its own above the name. A Package or a File is shallower and has room for two lines, so how it says so beside a name on two lines is settled here (D-85). An untouched Block has a thin dark edge, to part it from the one behind. How to compare stored images is FU-0020, and what building egui costs the gate FU-0019. In full below the map holds for a name of up to about 500 letters in the 580 pane: a longer one loses its start there, never the state, and is whole in the accessibility tree. The Space key is left free on the map: APP-0006 hides a change with it, and needs a Block that can be drawn as hidden.

## Out of scope
What Return on a Block does (APP-0005). Turning and zooming (APP-0007). Threads between Plates (FU-0004). Reached Blocks (1b).
