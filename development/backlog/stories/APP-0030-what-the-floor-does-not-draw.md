---
id: APP-0030
context: app
epic: APP
title: What a Function's floor doesn't draw
type: shell
wave: 23
branch: story/APP-0030-what-the-floor-does-not-draw
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/panels/**"
  - "crates/app/tests/**"
  - "crates/core/src/inside/**"
  - "crates/core/tests/**"
  - "development/design/**"
depends_on: [APP-0023]
decisions: [D-10, D-121, D-138, D-158, D-160, D-174, D-175, D-176, D-177]
blocked_by_oq: []
acceptance:
  - "Going into a Function of the current Step that changed while nothing drawn of it differs shows its changed lines in the pane beside it; for one of another Step a button beside the words leads to that Step and to those lines"
  - "The number of calls that were left out, and whether some came or went, is written at the edge of the floor, and pressing it lists them with their lines; Tab, Return and Escape work on it, and a Function without any has nothing there"
  - "Selecting a step says its lines in the line under the map, and marks them in the pane beside it if they are shown there, on the side of each Commit that has the step"
tasks:
  - "What else changed, and the calls that were left out"
  - "A step's lines in the pane"
---

## Intent
What the map leaves out of a Function is one press away, and a step leads your eye to its lines. So the map can be simple without hiding anything.

## Interface
`ComparedInside::left_out`, `ComparedInside::hides_a_change` and `StepInCommit::lines`, all of them there with APP-0023.

## Notes
Cut from APP-0023, whose plan review found it too large. Its first review has two findings that belong here: by D-158 the diff doesn't go to a Function of another Step, and the World says `NotCode` of every test. APP-0023 already says in words that something which isn't drawn changed.

Selecting a step doesn't move the pane (D-138).

After the third walk the calls matter more (“when the function is making dependency calls it's difficult to understand where those are”), and how all calls stand out is decided in D-186. D-184 and D-186 make the calls stand out that are steps. The ones left out are still this story's, and its second acceptance line stays as it is. APP-0034 shows the lines of a stop beside the map; the third line here is for a step that is selected while no value is followed.

## Out of scope
The source of a Function that didn't change (APP-0022). Going from a call into the Function it calls (Zoom 2).
