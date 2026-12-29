---
id: APP-0034
context: app
epic: APP
title: Follow a value through a Function, one press at a time
type: shell
wave: 26
branch: story/APP-0034-follow-a-value
model_tier: mid
paths:
  - "crates/app/src/**"
  - "crates/app/tests/**"
  - "crates/app/examples/**"
  - "crates/core/tests/follow.rs"
  - "crates/core/tests/insides/tree.rs"
  - "development/design/**"
depends_on: [CORE-0021, APP-0023, SVC-0017]
decisions: [D-94, D-95, D-138, D-150, D-158, D-174, D-175, D-176, D-177, D-184, D-189, D-190, D-193, D-194, D-195]
blocked_by_oq: []
acceptance:
  - "On publishing of a built Pull request like #710 the inputs stand above the map with their Types, Follow slug is the main button, as the first with a plain Type, and 13 presses of Next go through the stops of CORE-0021 in order, each with the card of D-184; Back goes the same way back, and the last has From the start and says that no step after it uses slug by name"
  - "At each stop the steps that don't belong to the value are faint, the lines of the step are lit and in view beside the map in the whole Function, its added and removed lines are marked, and the names that count are lit more strongly where D-193 finds one"
  - "A stop with steps further in has Go into it with their number; in there Next goes through that floor, its last stop has Back out and doesn't say that no step uses slug any more, and Escape and Back out come back to the same stop"
  - "B in the middle of a walk stays at the step, or goes to the last stop before it if it is no stop in the other version, because that lacks it or because it doesn't use the value there, or to the first; on a floor that the other version lacks the card says so and nothing is faint; with gate, which the version before lacks, nothing is faint, the card says so, and B again comes back to the stop"
  - "A click on a lit step goes there and one on a faint step selects it, after which Next goes on from the stop you were at; a second click or Return goes into a step with a floor; without a value a click does what D-177 says"
  - "Every way has the words of D-184 for what it leaves, readR2 of #538 never says that r === null ends the call, a way that doesn't leave has only the names of its steps, after can end inside where one of them can end the call, and the same holds for one that ends in panic!, and a step with a ? says can end the call, or can end this callback for one in an async block or a closure"
  - "A press on the picked input ends following, and so does going out of the Function, or a press of yours in the pane of the Steps that leads the diff somewhere; the diff is then back at the same line with the same changes folded, if the Marker is where it was; following itself touches neither the Marker nor Understood nor the notes"
  - "A Function that couldn't be read in one version can be followed in the other, and in the one that is missing the floor says why as today; in a version without the Function the card and the pane say This function isn't in the version before, and if its code can't be read the pane says The code of this function can't be read and the walk goes on"
  - "A Function that takes nothing in has Every step alone, one without a step has neither, and of 500 inputs those of two rows show with the number of the rest, which open"
  - "Everything can be done with Tab, Return, N, P, B and Escape, and a reader hears each stop with its number, its kind, its name, whether the call can end there, and the card"
  - "A stop with 2,000 steps and names of 1,000 letters takes at most 8 ms a frame on the Mac mini"
tasks:
  - "The walk and its card, with no window"
  - "The inputs, the card and the buttons, drawn by themselves"
  - "The code pane, the example, and all of it in the window"
---

## Intent
You see what a Function is given, take one of those things and walk with it to the end, so that you understand the Function by what happens to its data.

## Interface
`ComparedInside::follow`, `names_at`, `is_handed_in` and `places_of`, through the service's answer. The text of the Function comes from `Service::function_sources` (SVC-0017).

## Notes
- The look is the trial of #710 without values: https://claude.ai/artifact/D6mWmtDWTAjpGki93BhmZM , without Claude's sentences, which come with APP-0036, and without `Called by`.
- It needs nothing of the list. If APP-0032 isn't there yet, the map of the Function is reached from the big one.
- It changes `crates/app/src` as APP-0030 to APP-0033 do. The Orchestrator let its first part, which has new files alone, be built beside APP-0031. So is the second, which has new files alone too. The third waits until APP-0031 is in, and none of the others is built beside it (D-41).
- Three pull requests: the walk and its card without a window; the inputs, the card and the buttons drawn by themselves; the code pane and all of it in the window.
- Try the real program on `publishing`, `claims_for_routed` and `readR2` before each review. Then offer Stephen five minutes with it.

## Out of scope
Values. Following what comes out back to where it came from. Going on into the Function that is called.
