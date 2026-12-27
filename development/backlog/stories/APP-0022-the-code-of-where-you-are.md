---
id: APP-0022
context: app
epic: APP
title: The code of the Function you are in
type: shell
wave: 23
branch: story/APP-0022-the-code-of-where-you-are
model_tier: mid
paths:
  - "crates/app/src/**"
  - "crates/app/tests/**"
  - "development/design/pull-request-view.md"
depends_on: [APP-0021]
decisions: [D-20, D-94, D-95, D-108, D-136]
blocked_by_oq: []
acceptance:
  - "In a Function that didn't change, the pane on the right shows its source with line numbers and the path of its File, and says that it didn't change"
  - "In a changed Function of another Step it shows its source in the Commit that is shown, with a button that goes to its Step"
  - "Dragging, zooming and selecting leave the pane as it is; leaving the Function for anything but a File or a Function of the current Step brings back the diff as it was left, at the same line; going into one of those, also by Escape, brings its lines to the top; and what was hidden stays hidden in both"
  - "With before chosen, the source is the base's; a Function that this Commit doesn't have says so in words"
  - "While the source is read, the pane says so, and an answer that comes after you have left is dropped; a refusal is shown in words, with Try again"
tasks:
  - "The source beside the map"
  - "Back to the diff"
---

## Intent
You can go through code that the Pull request didn't touch and read it, so that the function flow can be followed beyond the change.

## Interface
`Panes` shows either the diff or a source, from the query for a Function's text that SVC-0005 has.

## Notes
It uses the rows of the diff pane. A long Function is read in full, within the limits of D-94.

## Out of scope
Going from a call to the Function it calls (Zoom 2). Who calls it (1b).
