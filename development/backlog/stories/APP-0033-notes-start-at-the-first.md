---
id: APP-0033
context: app
epic: APP
title: Notes that start at the first
status: done
type: shell
wave: 24
branch: story/APP-0033-notes-start-at-the-first
model_tier: mid
paths:
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/tests/**"
  - "development/design/**"
depends_on: [APP-0027, APP-0023]
decisions: [D-95, D-102, D-153, D-158, D-167, D-182, D-199, D-202]
blocked_by_oq: []
acceptance:
  - "The first time you go to a Step with notes since the Pull request was opened, note 1 is at the top of the diff, or as near to it as the pane scrolls, also if note 7 stands above it; no line is lit, you are at no note, and the focus is where it was"
  - "If Go to step N, or a click on a File or a Function, leads you to a Step, that place is at the top and not note 1, the first time too"
  - "Back in a Step, the line or the note that was at the top is there again and you are at the note you were at; if it is gone, what D-102 and D-167 say is at the top; after the Pull request is opened again it is the first time"
  - "Until you have been at a note of the Step, every note has the one button Start at 1 of 7, which goes to note 1, and a reader hears where it leads; after that the others have Go on from here"
  - "At the last note stands Back to 1, which goes to note 1 and has the focus when you come to the last by Next; the one note of a Step has Start here until you are at it, and then neither Next nor Back to 1"
  - "Notes that come while you are in the Step leave the top of the diff as it is, and a Step without notes opens at its first line the first time and where you left it after that"
  - "A Step whose diff hasn't been drawn yet, because its lines weren't there, or About this pull request or the code of a followed value stood in front of it, opens as the first time once it is, with the notes that are there by then, also those that come while its lines are read"
  - "The map of a Function and following a value change nothing of this: opening a map and going back leaves the diff where it is, and moving the Marker with a map open opens the Step as above"
tasks:
  - "Where a Step opens"
  - "The words of the buttons"
---

## Intent
Whoever begins to read where the page begins, begins with the first note, and always sees how to go on.

## Interface
None outside `panels` and `shell`. What is kept for each Step is the place at the top, the note you were at with the lines it was for, and whether you have been at a note, for as long as the Pull request is open.

## Notes
- It can be built before the other stories of this plan and doesn't wait for the answer to the trial. It waits for the last part of APP-0023, because both change `panels` and `shell` (D-41).
- #710 is the case to try by hand: note 7 of its fifth Step stands at the top of the first File.
- At the next walk, see whether “lost at how to move to the next item” is gone. Nobody has tried this yet.

## Out of scope
The order of the numbers. Keeping your place after a restart.
