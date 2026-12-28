---
id: APP-0028
context: app
epic: APP
title: The new map goes along with the code
type: shell
wave: 24
branch: story/APP-0028-annotations-on-the-new-map
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/tests/**"
  - "development/design/**"
depends_on: [APP-0022, APP-0023, APP-0030, APP-0027]
decisions: [D-119, D-136, D-138, D-139, D-153]
blocked_by_oq: []
acceptance:
  - "When you go to a note, the map goes to the Function its lines are in, before or after as the Annotation says, and lights up each step that has a line of it; an Annotation outside every Function shows its File"
  - "If you moved the map less than 2 seconds ago it stays, and the note has Show on the map; no note takes the focus or moves the Marker"
  - "A line with a question and an action, in two Annotations, lights up the diamond for the first and what follows it for the second, as far as the steps have the part; if the inside of the Function can't be shown, the Function itself is lit up"
  - "Going on in the diff without a button leaves the map where it is, and Back to where I was goes to the place from before the first Annotation"
  - "On a Function on the map whose lines have an Annotation, a reader hears it, and going in shows the number at its steps"
tasks:
  - "The map follows"
  - "The steps that are lit up"
---

## Intent
The same few lines are lit up in the code and in the flowchart, so that the picture and the words are about one thing.

## Interface
What a View does to the map (D-138, D-139), done by the window itself: no View is made and nothing goes to the service.

## Notes
- Which steps have a line is known from their `LineRange`s. A step has whole lines and no columns, so two steps on one line can't be told apart by it; the plan says what is lit up then, and whether the text of the part helps.
- The two seconds and `Back to where I was` are D-139's. Whichever of this story and APP-0024 comes first builds them.

## Out of scope
The Tour's own card and the way from it to the Annotations (APP-0024). An Annotation in a File that didn't change (FU-0126).
