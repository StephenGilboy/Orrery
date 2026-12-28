---
id: APP-0023
context: app
epic: APP
title: Into a Function in the window
type: shell
wave: 23
branch: story/APP-0023-into-a-function
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/wire/**"
  - "crates/app/tests/**"
  - "development/design/**"
depends_on: [APP-0013, APP-0021]
decisions: [D-80, D-119, D-120, D-121, D-136, D-138, D-160]
blocked_by_oq: []
acceptance:
  - "Going into claims_for_routed in the window asks for its steps and shows them; until they are there its floor is empty and says so"
  - "An answer for a Function that you have left is dropped, and one that is asked for again is there at once"
  - "Going into a step with steps inside opens them, and a diamond shows a band for each way; Escape goes out one level at a time"
  - "Before and after, by B or the buttons, change only what the change touched"
  - "A Function that can't be opened shows the reason in words, one sentence for each of CORE-0010's, with Try again where that can help"
  - "Going into a Function in which something else changed, such as a constant that is given back, says in words that something changed which is none of its steps, and the pane beside it shows the changed lines"
  - "Going into a Function that changed while nothing in the list of its steps, inputs, outputs and left-out calls differs, such as one that only became async or whose input only became optional, says so in words, and the pane beside it shows the changed lines"
  - "The number of calls that were left out is written at the edge of the floor, and pressing it lists them with their lines"
  - "Selecting a step says its name, its kind and what happened to it in the line under the map, and marks its lines in the pane beside it if they are shown there"
tasks:
  - "Ask for the steps and show them"
  - "What was left out, and what can't be opened"
---

## Intent
The way from the whole of Polyphony down to a single step of `claims_for_routed` is one zoom in the real window.

## Interface
SVC-0009's query, sent and answered as the other queries of the window are.

## Notes
This is the first time the window calls SVC-0009. #565 and #538 in the real program are part of the notes.

## Out of scope
Going from a call into the Function it calls (Zoom 2).
