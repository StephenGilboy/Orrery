---
id: APP-0023
context: app
epic: APP
title: Into a Function in the window
type: shell
status: done
wave: 23
branch: story/APP-0023-into-a-function
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/wire/**"
  - "crates/app/src/panels/**"
  - "crates/app/tests/**"
  - "crates/app/examples/**"
  - "crates/core/src/inside/**"
  - "crates/core/tests/**"
  - "development/design/**"
depends_on: [APP-0013, APP-0021]
decisions: [D-10, D-80, D-94, D-119, D-120, D-121, D-136, D-137, D-138, D-147, D-149, D-150, D-158, D-160, D-161, D-164, D-165, D-171, D-174, D-175, D-176, D-177]
blocked_by_oq: []
acceptance:
  - "Going into claims_for_routed in the window asks for its steps and shows them; until they are there its floor is empty and says so"
  - "An answer that comes after another Function was asked for, or for another Pull request, is dropped, and one of the last two Functions is there at once"
  - "Going into a step with steps inside opens them, and a diamond shows its bands, of which the eighth can say how many more ways there are and whether something in them changed; a way without steps and one that leaves say so in words; the row above the map, the words below it and a reader say which step you are in; Escape goes out one level at a time"
  - "Before and after, by B or the buttons, change only what the change touched"
  - "A Function that can't be opened shows the reason in words, one sentence for each of CORE-0010's, with Try again where that can help"
  - "A Function that changed while nothing drawn of it differs, be it a constant given back, a left-out call or only async, says in words that something which isn't drawn changed"
  - "Going through many Functions quickly reads one at a time, and of those that wait only the last"
  - "A Function 32 floors deep can be gone into to its last floor and out again, drawn without a number that isn't finite and with the last floor at its exact place"
  - "2,000 steps with 1,000-letter names and a reader take at most 8 ms a frame on the Mac mini, on the Function's floor and in a step"
tasks:
  - "Ask for the steps and show them, and what can't be opened"
  - "Into a step with steps"
  - "Into a decision"
---

## Intent
The way from the whole of Polyphony down to a single step of `claims_for_routed` is one zoom in the real window.

## Interface
SVC-0009's query, sent and answered as the other queries of the window are.

## Notes
This is the first time the window calls SVC-0009. #565 and #538 in the real program are part of the notes. The plan review cut the story: acceptances 7 and 8 and half of 6 are APP-0030's.

## Out of scope
What else changed, the left-out calls, and a step's lines in the pane: APP-0030.
Going from a call into the Function it calls (Zoom 2).
