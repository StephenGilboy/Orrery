---
id: APP-0028
context: app
epic: APP
title: The steps of a note light up on the Function's map
type: shell
wave: 28
branch: story/APP-0028-annotations-on-the-new-map
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/tests/**"
  - "development/design/**"
depends_on: [APP-0034, APP-0032, APP-0033, APP-0030, APP-0027]
decisions: [D-119, D-136, D-138, D-139, D-153, D-181, D-182]
blocked_by_oq: []
acceptance:
  - "When you go to a note while the map of the Function its lines are in is open, each step that has a line of it lights up, before or after as the Annotation says; with the list or the map of another Function there, nothing opens and nothing moves"
  - "The map moves only as far as the steps need to be in view, and not if you moved it less than 2 seconds ago; no note takes the focus or moves the Marker"
  - "A line with a question and an action, in two Annotations, lights up the diamond for the first and what follows it for the second, as far as the steps have the part; if the inside of the Function can't be shown, the Function itself is lit up"
  - "If you open the map of a Function while you are at a note in it, its steps are lit up at once"
  - "A reader hears at a step that a note is about it, and the step shows the number of the note"
tasks:
  - "The steps that are lit up"
---

## Intent
The same few lines are lit up in the code and in the flowchart, so that the picture and the words are about one thing.

## Interface
The lines of the note and those of the steps, both in the window already. Nothing goes to the service.

## Notes
- Which steps have a line is known from their `LineRange`s. A step has whole lines and no columns, so two steps on one line can't be told apart by it; the plan says what is lit up then, and whether the text of the part helps.
- Made smaller by D-181. The map went along to each note before, and now nothing opens by itself: the pane may show the list, and that is yours.
- The two seconds are D-139's. Whichever of this story and APP-0024 comes first builds them. `Back to where I was` is APP-0024's alone.
- The path of the branch is from before the story changed.

## Out of scope
The Tour's own card and the way from it to the Annotations (APP-0024). An Annotation in a File that didn't change (FU-0126).
