---
id: FU-0128
picked_up_by: ""
status: "open"
---

The tests that draw the window compare stored images, and those match only with the graphics driver in the gate's image. Outside it they fail for a missing driver, or differ by up to 237 pixels (APP-0015's notes). So a builder builds the test programs outside, runs them by hand inside the image, and works out how each time. 13 of the 63 stories with notes name it under `What slowed me down`, counted for the retrospective of 1a, and several of them ask for a script.

What settles it: one command that builds a test program of `app`, runs the tests it is asked for in the gate's image and leaves the pictures that differ where the builder can look at them. It says so when Docker isn't running or the image isn't there yet. `development/implementer-brief.md` then names it, and says which tests need it.

A script under `development/scripts/` is Stephen's to merge.
