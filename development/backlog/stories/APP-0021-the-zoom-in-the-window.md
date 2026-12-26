---
id: APP-0021
context: app
epic: APP
title: The zoom takes the place of Strata
type: shell
wave: 22
branch: story/APP-0021-the-zoom-in-the-window
model_tier: top
paths:
  - "crates/app/**"
  - "crates/core/src/map/**"
  - "crates/core/tests/**"
  - "crates/service/src/api/**"
  - "crates/service/src/open/**"
  - "crates/service/tests/**"
  - "crates/service/examples/**"
  - "development/architecture.md"
  - "GLOSSARY.md"
  - "development/design/**"
depends_on: [APP-0020]
decisions: [D-73, D-97, D-108, D-111, D-117, D-118, D-136, D-138]
blocked_by_oq: []
acceptance:
  - "Opening a Pull request shows the System; the current Step's pins are filled, and moving the Marker changes only that and where the diff is"
  - "Going into a File or a Function of the current Step brings its lines to the top of the diff, as D-111 says for selecting; Next change and Previous change go to the change's Function on the map"
  - "Going into a changed File or Function of another Step moves neither the Marker nor the diff; the line under the map says which Step it is in and has a button that goes there, and then its lines come to the top"
  - "Space on a changed Function of the current Step, and a change's checkbox in the diff, hide the change and show it again, as today; its pin is grey meanwhile, and that of its File and Application only if nothing of the Step in there is shown"
  - "The line under the map says for the selected thing, in words, its kind, its full name and what happened to it, and for an Application or a File what is left out of it"
  - "The empty states, warnings, keys that lead from pane to pane, and the words for a reader that the window has with Strata are there with the zoom"
  - "Opening another Pull request shows the System again, with its Applications in the same places"
  - "Strata, its legend and its Scene are gone from the code, and nothing refers to them but decisions and history"
tasks:
  - "The zoom in the pane, with the Marker and the diff"
  - "Hidden changes and the words under the map"
  - "Take Strata out"
---

## Intent
When you open a Pull request, the map is the new one, and it still leads to the diff and back.

## Interface
`app::shell` holds the zoom where it held `Strata`.

## Notes
- It changes three crates, since the layout and the query that only Strata uses go with it. Left behind, they would be dead code.
- Three pull requests, one for each task. Strata goes last, so each can be merged by itself.
- Going into a Function shows an empty floor with its name until APP-0023 is there. The code beside it is APP-0022's.
- It closes FU-0004, FU-0084, FU-0086 and FU-0089. Say in the notes how each is settled.
- `rehearse.py` runs against the window; keep it going.

## Out of scope
Steps inside a Function (APP-0013, APP-0023). The source of Functions that didn't change (APP-0022).
