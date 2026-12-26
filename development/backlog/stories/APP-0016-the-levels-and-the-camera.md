---
id: APP-0016
context: app
epic: APP
title: The levels of the zoom and the camera
type: shell
wave: 19
branch: story/APP-0016-the-levels-and-the-camera
model_tier: top
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/look/**"
  - "crates/app/src/lib.rs"
  - "crates/app/examples/**"
  - "crates/app/tests/**"
  - "crates/app/assets/**"
  - "development/design/**"
depends_on: [APP-0012, SVC-0010]
decisions: [D-11, D-28, D-80, D-95, D-127, D-128, D-129]
blocked_by_oq: []
acceptance:
  - "The System, an Application, and a File of a written World like #565 are drawn with the looks of D-127 and D-129, and each image is compared with the stored one"
  - "A cube, a sheet of code, one of tests, one of paper trail and a Function's block are told from each other by outline and sign alone; a stored image shows them in one colour"
  - "Pins stand on whatever holds a change, from the System down, with the Step's number, filled, as a ring or grey as D-129 says; what isn't in the Commit that is shown is a dashed outline at its place, and nothing else moves"
  - "A click on Counterpoint, then calls.rs, then claims_for_routed ends each time with that thing filling the pane, and Escape three times ends at the System; each place on the way is under the pointer's thing or on the path between"
  - "Dragging, the wheel, a pinch, the arrows, Return, +, −, 0 and B do what D-129's table says, also with the pointer at a corner of the pane; a press during a move ends it"
  - "Whatever is pressed in any order, the camera's place and size stay finite and some part of the System is in the pane"
  - "No name lies on another name or on a thing that isn't its own, at 40 views of the written World and of one with #538's numbers; the selected thing's name is always there"
  - "Ten floors deep, places on screen are right to a tenth of a point"
  - "A frame with all of Fermata's 78 Files open, and one during a move, stay within 8 ms in a release build, as measured in the notes; what is outside the pane or smaller than a point isn't drawn"
  - "A reader for the blind hears the way there, then the things on the floor you are on, each as its kind, name and what happened to it, and can go in and out"
  - "With reduced motion asked for, a move is complete in the next frame"
tasks:
  - "A picture for Stephen: pins, tick and ¶"
  - "Floors, solids and names"
  - "The camera and its moves"
  - "Pointer, keys and the reader"
---

## Intent
You see the whole System, know at a glance what is a cube, a file and a function, and get more as you go in.

## Interface
A view in `app::zoom` that takes SVC-0010's answer and gives back what was pressed, like `Strata`. The window doesn't show it yet: a small example does.

## Notes
- The trial that Stephen liked is https://claude.ai/artifact/BVBMN8dxUYNt29nmzzRGu2. It was drawn on a canvas in a browser and had no tests. Its numbers are in D-128 and D-129.
- **Before the code**, Stephen gets a picture of the pins with numbers, the ring, the tick and the `¶`, which the trial didn't have. Work goes on meanwhile.
- Places are worked out as `f64` from the thing you are in, and only then turned into the GPU's numbers.
- Clicks go by what is seen, as in slice 1a. A name in the Repository can be anything, so D-95's way of writing odd characters holds.
- How macOS says to reduce motion, and how two fingers differ from a wheel, are for the survey. No process may be started for it. If one can't be found out, it is a follow-up and the rest stands.
- An application for the *f* and the `¶` in the fonts that are there comes before a new font.

## Out of scope
Taking Strata's place in the window (APP-0017). Steps inside a Function (APP-0013). The Tour (APP-0019).
