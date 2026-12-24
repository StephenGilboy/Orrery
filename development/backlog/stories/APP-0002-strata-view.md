---
id: APP-0002
context: app
epic: APP
title: The Strata view
type: shell
wave: 3
branch: story/APP-0002-strata-view
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/look/**"
  - "crates/app/assets/fonts/**"
  - "crates/app/src/strata/**"
  - crates/app/tests/strata.rs
  - "crates/app/tests/snapshots/strata/**"
depends_on: [APP-0001, CORE-0005]
decisions: [D-01, D-11, D-25, D-28, D-51, D-54, D-61, D-65]
blocked_by_oq: []
acceptance:
  - "The view of a Scene fixture shaped like #565, its 33 Packages and eight Functions included, matches the stored image, and the reviewer has compared that image with development/design/pull-request-view.md"
  - "Every Block is in the accessibility tree with its full name and state, for example claims_for_routed, body changed, and the selected one shows both in full below the map"
  - "With the focus on the map, the selection starts on the first Files Block of the current Step; arrow keys move it to the next Block in that direction and stop at the edge, and Page Up and Page Down move it to the Plate above or below"
  - "Orbit and zoom are bound to the pointer and to keys listed in the view, and reset returns the camera to the values written in the test"
  - "A camera move is complete in the next frame"
  - "Changed, removed, tests and untouched Blocks differ by outline or word as well as by colour, checked in a greyscale image"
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
The module `look` holds the one table of colours and sizes and the three fonts of the design page, with their licence files beside them; APP-0003 and APP-0004 use it. Tested against a Scene fixture, with no service; the first real one is APP-0005. The view works out nothing about the change: a missing fact goes into the Scene. It takes the Plates from the Scene and does not assume there are three, and it names the selected Block by its id (D-61). Opening another Pull request starts the selection again, as the third line says. The decision of APP-0001 must be a pass, and says whether D-51 changed.

## Out of scope
What Return on a Block does (APP-0005). Threads between Plates (FU-0004). Reached Blocks (1b).
