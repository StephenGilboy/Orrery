---
id: APP-0022
context: app
epic: APP
title: The code of a Function that a step calls
type: shell
wave: 28
branch: story/APP-0022-the-code-of-where-you-are
model_tier: mid
paths:
  - "crates/app/src/**"
  - "crates/app/tests/**"
  - "development/design/pull-request-view.md"
depends_on: [APP-0032]
decisions: [D-20, D-94, D-95, D-108, D-136, D-181, D-182]
blocked_by_oq: []
acceptance:
  - "For a step that calls a Function of the Repository, a press shows that Function's source in the pane on the right, with line numbers and the path of its File, and says whether it changed"
  - "If it changed in another Step, its source is that of the Commit that is shown, with a button that goes to its Step"
  - "Dragging, zooming and selecting leave the pane as it is; a button, Escape in the pane and going back to the list bring back the diff as it was left, at the same line and with the same changes folded"
  - "A step that calls nothing of the Repository, or something that can be more than one Function, says so in words and shows no source"
  - "With before chosen, the source is the base's; a Function that this Commit doesn't have says so in words"
  - "While the source is read, the pane says so, and an answer that comes after you have left is dropped; a refusal is shown in words, with Try again"
tasks:
  - "The source beside the map"
  - "Back to the diff"
---

## Intent
At a step that calls other code you can read that code, changed or not, without losing the Function you are in.

## Interface
`Panes` shows either the diff or a source, from the query for a Function's text that SVC-0005 has.

## Notes
- **Not to be started yet.** Changed by D-181: it followed where you are on the big map, and from the list you hardly get to a Function that didn't change. Which Function a step calls has to be decided first, by its name and what it says when a name fits several. That comes with the plan for following a value, after Stephen's answer to the trial.
- It uses the rows of the diff pane. A long Function is read in full, within the limits of D-94.

## Out of scope
The map of the Function that is called (Zoom 2). Who calls it (1b).
