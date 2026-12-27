---
id: APP-0020
context: app
epic: APP
title: Going in and out on the map
status: done
type: shell
wave: 21
branch: story/APP-0020-in-and-out
model_tier: top
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/lib.rs"
  - "crates/app/src/panels/draw.rs"
  - "crates/app/Cargo.toml"
  - "crates/app/examples/**"
  - "crates/app/tests/**"
  - "development/design/**"
depends_on: [APP-0019, APP-0025]
decisions: [D-28, D-80, D-136, D-138, D-147, D-149, D-150]
blocked_by_oq: []
acceptance:
  - "A click on Counterpoint, then calls.rs, then claims_for_routed ends each time with that thing filling the pane, and Escape three times ends at the System, also as fast as you can press"
  - "On the way from one thing to another a move follows D-138's path and time, and a thing opens between 34% and 74% of its size; a press, a key or the wheel ends the move where it is and does what it always does; but Escape goes out from where the move was going, and neither the second press of a double click nor what a trackpad sends after the fingers are lifted ends one"
  - "Dragging, the wheel, a pinch, the arrows, Return, Escape, +, − , 0 and B do what D-138's table says, also with the pointer at a corner of the pane; what is under the pointer stays under it while zooming, unless the last of the System would leave the pane"
  - "The way there is shown above the map with a button for each part, and is that of the deepest open thing under the middle of the view; it says so if that thing isn't in the version shown"
  - "With a System without groups the row above the map is its name, `Before` and `After`; a click, Return and the arrows do nothing, and Escape and the limits work as elsewhere"
  - "A click goes into what is seen at that point, also where a tall cube stands in front of another; on the floor you are on it leaves nothing selected"
  - "Whatever is pressed in any order, and whatever size the pane gets, the camera's place and size stay finite and some part of the System is in the pane"
  - "With reduced motion asked for, a move is complete in the next frame; and a frame during a move stays within 8 ms in a release build, as measured in the notes"
  - "A reader for the blind can go in and out, and hears where it is after each move"
tasks:
  - "The moves"
  - "Pointer and keys"
  - "The way there and the reader"
---

## Intent
You go from the whole System into a Function and back with single clicks, and always know where you are.

## Interface
The view of APP-0019 gets a camera of its own. `Zoom::show` and `Zoom::show_way`, the row above the map, give back what was gone into or selected, as `Strata` does for a press. `go_into` starts a move from outside, and `reduce_motion` makes every move take one frame.

## Notes
- The trial is https://claude.ai/artifact/BVBMN8dxUYNt29nmzzRGu2. Its `fly` in `/map.js` has the path of van Wijk and Nuij.
- How macOS says to reduce motion, and how two fingers differ from a wheel, are for the survey. No process may be started for it. If one can't be found out, it is a follow-up and the rest stands.
- Hiding a change with Space needs the window's state and is APP-0021's.

## Out of scope
Taking Strata's place in the window (APP-0021).
