---
id: APP-0037
context: app
epic: APP
title: The code of a whole Function beside its map
status: done
type: shell
wave: 26
branch: story/APP-0037-the-code-beside-the-map
model_tier: mid
paths:
  - "crates/app/src/follow/**"
  - "crates/app/src/panels/**"
  - "crates/app/tests/**"
  - "crates/app/examples/**"
  - "development/design/**"
depends_on: [SVC-0017]
decisions: [D-54, D-95, D-184, D-190, D-193]
blocked_by_oq: []
acceptance:
  - "The lines of the step are lit and in view in the whole Function, its added and removed lines are marked, and the names that count are lit more strongly where D-193 finds one"
  - "In a version without the Function the pane says This function isn't in the version before, or after, and if its code can't be read the pane says The code of this function can't be read; without a step to show, the code stands there and nothing is lit"
  - "At another stop, also one on the same lines, and in the other version the code moves as little as brings the lines of the step into view, the first of them always and the others as far as there is room; it doesn't move if they are there, nor by itself at any other time, so you can scroll away; at another width the line at the top stays there"
  - "Tab leads to the pane, which shows that it has the focus, and then the keys that scroll the diff scroll it; a reader hears each line in view with its number, whether it was added or removed, and whether it is of this step, cut as in the diff"
  - "On the Mac mini a frame takes at most 8 ms with 100,000 lines and with one line of 1 MB that is lit and has names, at rest, while scrolling and when B or Next is pressed; the first frame of each version at a width, also at the first B, may take longer, and its time is in the notes"
tasks:
  - "The pane, drawn by itself, with its example"
---

## Intent
While you follow a value on the map of a Function, you read the code of the step that you are at, in the whole Function and not in the few lines of a diff. This is that pane by itself.

## Interface
`app::follow::code::Code::show(ui, shown, at)`: the code of one version, or why there is none; and the step that the card is about, if there is one, with its id, its lines and the names that count. The code comes as the same `Arc<FunctionSource>` in each frame. It is given everything and asks for nothing. The code is a `FunctionSource` of SVC-0017.

## Notes
Cut from APP-0034, whose third part came to four pull requests with it. Its first two acceptances are lines of that story. The others say what those leave open. APP-0034 puts the pane in the window. It opens parts of `crates/app/src/panels` for the crate. APP-0031 changes that folder too, and this story waited for it (D-41) until its last part was left, which changes none of the same lines. The Orchestrator then let this one go first.

## Out of scope
Which lines and names those are (APP-0034 and SVC-0017), and when the pane is seen. Colours for the language. The code of what a step calls (APP-0022).
