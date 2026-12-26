---
id: APP-0016
context: app
epic: APP
title: The System, Applications, Files and Functions drawn
type: shell
wave: 20
branch: story/APP-0016-the-levels-of-the-zoom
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
  - "No name lies on another name or on a thing that isn't its own, at 40 views of the written World and of one with #538's numbers; the selected thing's name is always there, and so are all fourteen of Polyphony's in the first view of a pane 580 by 600"
  - "Ten floors deep, places on screen are right to a tenth of a point"
  - "A frame with all of Fermata's 78 Files on screen stays within 8 ms in a release build, as measured in the notes; what is outside the pane or smaller than a point isn't drawn"
  - "A reader for the blind hears the way there, then the things on the floor you are on, each as its kind, name and what happened to it"
tasks:
  - "A picture for Stephen: pins, tick and ¶"
  - "Floors, solids and names"
  - "The words for a reader"
---

## Intent
You see the whole System, and know at a glance what is an application, a file and a function.

## Interface
A view in `app::zoom` that takes SVC-0010's answer and a place for the camera. The window doesn't show it yet: a small example does.

## Notes
- The trial that Stephen liked is https://claude.ai/artifact/BVBMN8dxUYNt29nmzzRGu2. It was drawn on a canvas in a browser and had no tests. Its numbers are in D-128 and D-129.
- **Before the code**, Stephen gets a picture of the pins with numbers, the ring, the tick and the `¶`, which the trial didn't have. Work goes on meanwhile.
- Places are worked out as `f64` from the thing you are in, and only then turned into the GPU's numbers.
- A name in the Repository can be anything, so D-95's way of writing odd characters holds.
- Look for the *f* and the `¶` in the fonts that are there before adding one.

## Out of scope
Moving the camera (APP-0020). Taking Strata's place in the window (APP-0017). Steps inside a Function (APP-0013).
