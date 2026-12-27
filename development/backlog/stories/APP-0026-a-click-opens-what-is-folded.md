---
id: APP-0026
context: app
epic: APP
title: A click on the map opens what is folded
status: done
type: shell
wave: 21
branch: story/APP-0026-a-click-opens-what-is-folded
model_tier: mid
paths:
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/strata/**"
  - "crates/app/tests/panels/**"
  - "crates/app/tests/shell/**"
  - "crates/app/tests/strata.rs"
  - development/design/pull-request-view.md
depends_on: [APP-0018]
decisions: [D-73, D-102, D-111, D-117, D-130, D-148, D-152]
blocked_by_oq: []
acceptance:
  - "A click on a folded Function of the current Step on the map selects it, opens its change, and its File if that is folded, and brings its first line to the top of the diff. The map and the bar say that it is open"
  - "A click on a File of the current Step that is folded opens the File and brings its path to the top. Its changes are folded or open as they were; one whose only change is All of this file shows its lines"
  - "Return does the same as the click with what is selected. Every other change and File stays folded or open by itself as it was, and a click on what is open folds nothing"
  - "Moving the selection on the map with the arrow keys, Page Up or Page Down opens nothing, and neither does a click on a Package or on a Block of another Step"
  - "Space folds a Function that a click opened, and opens it again, as before"
  - "With Whole file on, the diff goes to the first line of what was opened once its lines are read"
tasks:
  - "The click, from the map to the diff"
---

## Intent
You see a folded function on the map, click it, and read it. Stephen, after he used the folding on Dec 27, 2026: “I think when I click on a folded fuction I'd want it to select and unfold in the text view pane.”

## Interface
`app::strata::Pressed` says which Block was clicked, beside which one is selected. `app::panels::Panes` opens it.

## Notes
- D-130 had it that nothing opens by itself, so that the arrows don't undo your choice while you move over the map. That stays for the arrows. A click is a choice of its own.
- The new map has to do the same: FU-0125, for APP-0021. Nothing of `app::zoom` is touched here.

## Out of scope
Colours for syntax (FU-0088). Folding a File from the map.
