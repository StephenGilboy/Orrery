---
id: APP-0018
context: app
epic: APP
title: Fold the changes
status: done
type: shell
wave: 20
branch: story/APP-0018-fold-the-changes
model_tier: top
paths:
  - "crates/core/src/change/lines/**"
  - "crates/core/tests/**"
  - "crates/service/src/api/**"
  - "crates/service/tests/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/strata/**"
  - "crates/app/src/wire/**"
  - crates/app/src/look/mod.rs
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [APP-0017]
decisions: [D-15, D-61, D-73, D-94, D-102, D-108, D-111, D-112, D-117, D-118, D-128, D-130, D-143, D-146, D-148]
blocked_by_oq: []
acceptance:
  - "The Core gives the lines of a File by its changes, as D-130 says: for each its added and removed lines and up to three unchanged lines around each stretch, which ends before a line of another change. For any File each added and each removed line is under exactly one change and marked as added or removed there, and no line of another change stands there as unchanged, tested with made-up Files too"
  - "With Whole file off the lines of a change stand right under its rows; with it on the whole File stands once below all its changes, with the lines of folded ones as D-73 says for hidden ones"
  - "An arrow stands before each File but those without lines, and before each change, but a File whose only change is All of this file has one arrow. A click on the row, Space and Return turn it, and a key that is held down counts once. The accessibility tree says of each whether it is open"
  - "A folded change has its rows and no lines, and an open one without a changed line says No line of it changed. A folded File has its path, what happened to it and its number of lines, that it was read in part if so, and none of its changes. Opened again, a File has the same changes folded as before"
  - "The bar says how many changes are folded, those in a folded File too, in the three forms of D-130. Fold all leaves the Files as they are, but for those whose only change is All of this file, and Unfold all opens them. Fold all is dim when the bar says that all are folded, and Unfold all when it says none. Next change and Previous change leave one change open, with its File, and fold every other"
  - "On the map each folded change says folded, those in a folded File too. Space on one opens it and its File; on one that is open it folds it"
  - "A Function selected on the map comes to the top by its first line, by its row if it is folded or has no line, and by the path of its File if that is folded, and nothing opens"
  - "Going to another Step or opening a Pull request opens everything, whoever does it. Nothing is stored, and what the Narrator reads is the same with anything folded, byte for byte"
  - "In a Step with one change that change can be folded, and the bar has only Whole file, and 1 change, folded beside it once it is folded"
  - "The largest Step that Orrery shows (D-94) is folded and opened again without a new reading of the Files, and the time of both is in the notes of the pull request"
security:
  - "Given a Pull request with a change in every File, when any of it is folded, then the bar that stays in view says so, and no Step starts with a folded change"
  - "Given a File of 2 MB with thousands of changed Functions, when its lines are given by change, then the limit of D-94 counts every line that is given, those that stand under two changes twice, and what is beyond it is said as before"
tasks:
  - "First pull request: the lines by change in the Core, and a query for them beside the one that the Narrator reads"
  - "Second pull request: the outline, with the lines of each change right under it, and your place in it"
  - "Third pull request: folding, with the arrows, the bar and the map, the design page and the stored images"
---

## Intent
Stephen can put away what he has read or doesn't need, and see a Step as a short list of files and functions before he opens one.

## Interface
Beside the lines of a whole File, a way to ask the service for the lines by change, each with the id of its change. The window holds which changes and which Files are folded.

## Notes
- [The mock-up](../../design/window-after-the-walk.png) shows the outline folded, and with one function open. It lacks the numbers of the lines and the rest of the bar.
- Folding is what `panels::choice` holds as hidden. A folded File is new, and must not lose which of its changes were folded.
- `diff_lines` with all other changes hidden isn't the answer: it gives their added lines as unchanged ones. It also puts the lines in order at each call. Do that once a File, or one with a thousand changes takes a thousand times as long.
- Folding needs no new reading when `Whole file` is off, since the lines of the other changes don't depend on it. With it on they do, and the query of today answers, with an added line of a folded change drawn as unchanged (D-73).

## Out of scope
Files that depend on the changed one: they come with milestone 1b, on the map. Remembering what is folded. A heading that stays in view while its lines scroll.
