---
id: APP-0007
context: app
epic: APP
title: Turn and zoom the map
status: done
type: shell
wave: 5
branch: story/APP-0007-turn-and-zoom
model_tier: mid
paths:
  - crates/app/Cargo.toml
  - "crates/app/src/look/**"
  - "crates/app/src/strata/**"
  - crates/app/tests/strata.rs
  - "crates/app/tests/scenes/**"
  - "crates/app/tests/snapshots/strata/**"
  - development/design/pull-request-view.md
depends_on: [APP-0002]
decisions: [D-11, D-28, D-54, D-70, D-71, D-85, D-86]
blocked_by_oq: []
acceptance:
  - "Orbit and zoom are bound to the pointer and to keys listed in the view, and reset returns the camera to the values written in the test"
  - "A camera move is complete in the next frame"
  - "The camera turns at most 45 degrees to either side and looks down at 20 to 80 degrees, so that Right on the keyboard stays right on screen; zoomed all the way out, the whole map is in the pane at every angle, and zoomed in, the upright rectangle around the map covers the pane on each way on which it is larger, and is in the middle on the other"
  - "The selected Block is in the pane after any move of the selection or the camera, and when something is in front of it, its white line is drawn over that"
  - "A click selects the Block that is seen there, from every angle; a double click activates the one its first click selected, which stays selected; and a name is written only where nothing is in front of it"
  - "In a map with no Block, turning and 0 work and zooming does nothing"
tasks:
  - "Turning"
  - "What is seen when one sheet covers another"
  - "Zooming, and keeping the selected Block in view"
  - "The line that lists the keys"
---

## Intent
You can look at the map from another side and go closer to a crowded part of it, with the pointer or the keyboard, and one key brings you back to the first view.

## Interface
Nothing new goes in or out of the view: the camera is its own, and nothing of it is stored.

## Notes
- The two first lines were APP-0002's. That story has the first camera (D-85), which fits any Scene, and the shader already draws whichever side of a Block faces the eye.
- A first proposal from APP-0002's plan: Shift and an arrow turn by 5 degrees; `+` and `−` zoom by a quarter around the selected Block; `0` resets; dragging turns; the wheel or a pinch zooms around the pointer. Say which keys count for `+` and `−` on a keyboard where one needs Shift. The nearest zoom goes by the size of a Block on screen and not by a factor, so that a Block in a map of 100 rows can be read as well as one in a small map.
- When zoomed in, labels may be larger than 11 points, in a few fixed sizes (D-71).
- The arrows, Page Up and Page Down, Return and Space keep what they do.
- APP-0006 changes the same module and comes after this one.

## Out of scope
An animated camera (D-54). The continuous zoom from the System into a Function (Zoom 1, D-80).
