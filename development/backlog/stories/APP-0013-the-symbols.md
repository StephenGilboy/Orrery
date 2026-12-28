---
id: APP-0013
context: app
epic: APP
title: The symbols
status: done
type: shell
wave: 22
branch: story/APP-0013-the-symbols
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - crates/app/src/lib.rs
  - "crates/app/examples/**"
  - "crates/app/tests/**"
  - "crates/core/src/inside/place/**"
  - crates/core/tests/inside_layout.rs
  - "development/design/**"
depends_on: [APP-0025, SVC-0009]
decisions: [D-11, D-28, D-80, D-119, D-120, D-121, D-122, D-136, D-137, D-138, D-147, D-149, D-150, D-161, D-171, D-174, D-175]
blocked_by_oq: []
acceptance:
  - "claims_for_routed of #565, from an answer written by hand, is drawn on one floor with its sheets, its diamond, its funnel and its cubes, and with the arrows of D-138 between them; the image is compared with the stored one"
  - "Each of the six symbols of Zoom 1 is told from the others by its outline alone; the stored image shows them in one colour"
  - "Shown before, the funnel is there and the cube of the head is an outline at its place; shown after, the other way round; and nothing else moves"
  - "A step that was changed, added or removed has an orange outline, and one with a change inside it a pin, and so has one that is the same but uses something that only one Commit has; the line under the map says in words which it is, so that no colour is needed to tell"
  - "The lines of what is used are drawn for the selected step and the one under the pointer, and for no other"
  - "Each name is written under its symbol, as D-138 says, and left out rather than laid over another; the whole text is in what a pointer resting on it shows"
  - "A reader for the blind hears the steps in order, each with its symbol in words, its name and what happened to it"
  - "A Function of which one Commit can't be taken apart shows the other's steps without a sign of change and says so in words, and its floor says so when the first is shown; one without anything inside says that there are no steps to show"
  - "65,600 inputs, 2,000 steps and 100,000 lines on one floor take at most 8 ms a frame on the Mac mini; the words say how many inputs or lines aren't shown, and whether an input that isn't shown changed"
tasks:
  - "The six shapes"
  - "Names, states, arrows and lines"
  - "The words for a reader"
---

## Intent
You can read what a Function does before you read a word: that it decides here, filters there and gives this back. And you see at a glance which of it the change touched.

## Interface
Draws the floors that SVC-0009 hands out, in the view of APP-0019. `Zoom::show_inside` takes the answer for a Function. The Core says which steps on a Function's floor have a pin and which lines run there (D-174).

## Notes
Stephen has seen the six shapes in the trial (https://claude.ai/artifact/BVBMN8dxUYNt29nmzzRGu2) and liked them. There the steps of `claims_for_routed` had plain names written by hand. On the real map a step has its name from the code, and plain ones come with a View (D-139, APP-0024). The window shows them with APP-0023; until then they are seen in stored images and in the example. A step can be selected here, and gone into with APP-0023.

## Out of scope
The double-edged cube and the cylinder (Zoom 2).
