---
id: APP-0037
context: app
epic: APP
title: The code of a whole Function beside its map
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
depends_on: [SVC-0017, APP-0031]
decisions: [D-54, D-95, D-184, D-190, D-193]
blocked_by_oq: []
acceptance:
  - "The lines of the step are lit and in view beside the map in the whole Function, its added and removed lines are marked, and the names that count are lit more strongly where D-193 finds one"
  - "In a version without the Function the pane says This function isn't in the version before, or after, and if its code can't be read the pane says The code of this function can't be read"
  - "The code moves only if the lines of the step aren't in view, and then as little as shows them, their first line first; at another width the line at the top stays there"
  - "With the focus in the pane the keys that scroll the diff scroll it, and a reader hears each line with its number and whether it was added or removed"
  - "A Function of 100,000 lines takes at most 8 ms a frame on the Mac mini, but for the first at a width, whose time is in the notes"
tasks:
  - "The pane, drawn by itself, with its example"
---

## Intent
While you follow a value on the map of a Function, you read the code of the step that you are at, in the whole Function and not in the few lines of a diff. This is that pane by itself.

## Interface
`app::follow::code::Code::show(ui, shown, lit, names)`: the code of one version, or why there is none; the lines of the step; and the names that count. It is given everything and asks for nothing. The code is a `FunctionSource` of SVC-0017.

## Notes
Cut from APP-0034, whose third part came to four pull requests with it. Its first two acceptances are lines of that story with their words. APP-0034 puts the pane in the window. It opens parts of `crates/app/src/panels` for the crate, so it waits for APP-0031 (D-41).

## Out of scope
Which lines and names those are (APP-0034 and SVC-0017), and when the pane is seen. Colours for the language. The code of what a step calls (APP-0022).
