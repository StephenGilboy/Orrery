---
id: APP-0002
context: app
epic: APP
title: The Strata view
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
  - "crates/app/tests/snapshots/strata/**"
depends_on: [APP-0001, CORE-0008]
decisions: [D-01, D-11, D-25, D-28, D-51, D-54, D-61, D-65, D-70, D-71]
blocked_by_oq: []
acceptance:
  - "The view of a Scene fixture shaped like #565, its 33 Packages and eight Functions included, matches the stored image, and the reviewer has compared that image with development/design/pull-request-view.md"
  - "Every Block is in the accessibility tree with its full name and state, for example claims_for_routed, body changed, or counterpoint, changed: code, and the selected one shows both in full below the map"
  - "With the focus on the map, the selection starts on the first Files Block of the current Step; arrow keys move it to the next Block in that direction and stop at the edge, and Page Up and Page Down move it to the Plate above or below"
  - "The first camera has every Block in the pane, and in the fixture no sheet covers a Block of the next; with twelve rows of Files none does either"
  - "Orbit and zoom are bound to the pointer and to keys listed in the view, and reset returns the camera to the values written in the test"
  - "A camera move is complete in the next frame"
  - "Changed, removed, tests, paper trail and untouched Blocks differ by outline or word as well as by colour, checked in a greyscale image"
  - "The sheets drawn are the ones the Scene lists, by their names: a Scene that lists three and holds no Block draws three empty sheets, one that lists two draws two, and a Scene of 300 Blocks draws"
tasks:
  - "Fonts and colours"
  - "Draw sheets and Blocks"
  - "Labels and states"
  - "Camera and keys"
  - "The accessibility tree"
---

## Intent
You see at a glance where a change sits in the whole. The map works from the keyboard and can be read without seeing it.

## Interface
In: a `Scene`, the Marker's Step and which Files Blocks it holds. Out: which Block is selected and which was activated.

## Notes
The module `look` holds the one table of colours and sizes and the three fonts of the design page, with their licence files beside them; APP-0003 and APP-0004 use it. Tested against a Scene fixture, with no service; the first real one is APP-0005. The view works out nothing about the change: a missing fact goes into the Scene. It takes the Plates from the Scene and does not assume there are three, and it names the selected Block by its id (D-61). Opening another Pull request starts the selection again, as the third line says. APP-0001 passed (D-71), and D-70 is the arrangement to draw: `development/design/ui-spike-map-better.png` shows it, with the first camera 50 degrees up and 5 to the side. When a Scene has so many rows that one sheet would come in front of another, the camera starts farther back. On a Functions Block “removed” stands on a line of its own above the name. A Package or a File is shallower and has room for two lines, so how it says so beside a name on two lines is settled here; if that changes how a name is broken or how big a Block is, it is a change to the Core (D-11). An untouched Block has a thin dark edge, to part it from the one behind. How to compare stored images is FU-0020, and what building egui costs the gate FU-0019. The Space key is left free on the map: APP-0006 hides a change with it, and needs a Block that can be drawn as hidden.

## Out of scope
What Return on a Block does (APP-0005). Threads between Plates (FU-0004). Reached Blocks (1b).
