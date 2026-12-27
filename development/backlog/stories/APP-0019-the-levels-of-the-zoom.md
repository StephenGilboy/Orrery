---
id: APP-0019
context: app
epic: APP
title: The System, Applications, Files and Functions drawn
status: done
type: shell
wave: 20
branch: story/APP-0019-the-levels-of-the-zoom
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
decisions: [D-11, D-28, D-71, D-80, D-85, D-95, D-136, D-137, D-138, D-140, D-146, D-147]
blocked_by_oq: []
acceptance:
  - "The System, an Application, and a File of a written World like #565 are drawn with the looks of D-136 and D-138, and each image is compared with the stored one"
  - "A cube, a sheet of code, one of tests, one of paper trail and a Function's block are told from each other by outline and sign alone; a stored image shows them in one colour"
  - "Pins stand on whatever holds a change, from the System down, with the Step's number, filled or as a ring as D-138 says, and grey on each thing that the view is told is left out; what isn't in the Commit that is shown is a dashed outline at its place, and nothing else moves"
  - "No name lies on another name or on a thing that isn't its own, at 40 views of the written World and of one with #538's numbers; the selected thing's name is there wherever the thing is drawn, all of it up to six rows, in the pane, on a ground of its own that may cover other things but no name; and all fourteen of Polyphony's are there in the first view of a pane 580 by 600"
  - "Ten floors deep, places on screen are right to a tenth of a point"
  - "A frame with all of Fermata's 78 Files on screen stays within 8 ms in a release build, as measured in the notes; what is outside the pane or smaller than a point isn't drawn"
tasks:
  - "A picture for Stephen: pins, tick and ¶"
  - "Floors and solids"
  - "Names"
  - "Signs and pins"
---

## Intent
You see the whole System, and know at a glance what is an application, a file and a function.

## Interface
A view in `app::zoom` that takes SVC-0010's World, a place for the camera, the current Step, which Commit is shown, the selected thing, and the things of which every change of the current Step is left out (FU-0119). The System's name isn't drawn, so APP-0025, whose reader hears it, brings it. The window doesn't show it yet: a small example does.

## Notes
- The trial that Stephen liked is https://claude.ai/artifact/BVBMN8dxUYNt29nmzzRGu2. It was drawn on a canvas in a browser and had no tests. Its numbers are in D-137 and D-138.
- **Before the code**, Stephen gets a picture of the pins with numbers, the ring, the tick and the `¶`, which the trial didn't have. Work goes on meanwhile.
- Places are worked out as `f64` from the thing you are in, and only then turned into the GPU's numbers.
- A name in the Repository can be anything, so D-95's way of writing odd characters holds.
- Look for the *f* and the `¶` in the fonts that are there before adding one.

## Out of scope
Moving the camera (APP-0020). Taking Strata's place in the window (APP-0021). Steps inside a Function (APP-0013). What a reader for the blind hears, and what stands on an empty floor: that was here and is APP-0025 since the plan review.
