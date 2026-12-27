---
id: APP-0021
context: app
epic: APP
title: The zoom takes the place of Strata
status: done
type: shell
wave: 22
branch: story/APP-0021-the-zoom-in-the-window
model_tier: top
paths:
  - "crates/app/**"
  - "crates/core/src/map/**"
  - "crates/core/src/world/**"
  - "crates/core/tests/**"
  - "crates/service/src/api/**"
  - "crates/service/src/open/**"
  - "crates/service/src/lib.rs"
  - "crates/service/tests/**"
  - "crates/service/examples/**"
  - "development/architecture.md"
  - "GLOSSARY.md"
  - "development/design/**"
  - "Cargo.toml"
  - "Cargo.lock"
depends_on: [APP-0020]
decisions: [D-73, D-97, D-108, D-111, D-117, D-118, D-130, D-136, D-138, D-148, D-150, D-152, D-158]
blocked_by_oq: []
acceptance:
  - "Opening a Pull request shows the System; the current Step's pins are filled, and moving the Marker changes only that, where the diff is and the mark in it; what you selected stays, and nothing is selected for you"
  - "Going into a File or a Function of the current Step brings its lines to the top of the diff: going in by a click, Return or a reader's press opens it if it is folded, as D-152 says, and going out, to what you are in or what is around it, opens nothing; selecting with the arrows does neither; Next change and Previous change go to the change's Function on the map"
  - "Going into a changed File or Function of another Step moves neither the Marker nor the diff; the line under the map says which Step it is in and has a button, Go to step N, that goes there, and then its lines come to the top while the map stays"
  - "Space folds a changed Function of the current Step, the selected one or the one you are in, and opens it again, and so does an arrow in the diff for a change or a File; its pin is grey meanwhile, and that of its File and Application only if nothing of the Step in there is open"
  - "The line under the map says for the selected thing, or else for the one you are in, in words, its kind, its full name and what happened to it, and for an Application or a File what is left out of it"
  - "The empty states, warnings, keys that lead from pane to pane, and the words for a reader that the window has with Strata are there with the zoom"
  - "With a System without groups the window works as with any other: the line names the System and has no button"
  - "Opening another Pull request shows the System again, with its Applications in the same places"
  - "Strata, its legend and its Scene are gone from the code, and nothing refers to them but decisions and history"
tasks:
  - "The zoom in the pane, with the Marker and the diff"
  - "Folded changes and the words under the map"
  - "Take Strata out"
---

## Intent
When you open a Pull request, the map is the new one, and it still leads to the diff and back.

## Interface
`app::shell` holds the zoom where it held `Strata`. `Zoom::show_below(ui, left_out)` writes the line and gives the thing whose button was pressed, `Pressed` says whether you went out and what Space was on, and `core::world::folded_things` gives what is grey.

## Notes
- It changes three crates, since the layout and the query that only Strata uses go with it. Left behind, they would be dead code.
- Three pull requests, one for each task. Strata goes last, so each can be merged by itself.
- Going into a Function shows an empty floor with its name until APP-0023 is there. The code beside it is APP-0022's.
- It closes FU-0004, FU-0084, FU-0086 and FU-0089. Say in the notes how each is settled.
- `rehearse.py` runs against the window; keep it going.

## Out of scope
Steps inside a Function (APP-0013, APP-0023). The source of Functions that didn't change (APP-0022).
