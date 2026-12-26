---
id: APP-0009
context: app
epic: APP
title: What the first test of the window found
status: done
type: shell
wave: 12
branch: story/APP-0009-what-the-first-test-found
model_tier: mid
paths:
  - "crates/app/src/strata/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
depends_on: [APP-0005]
decisions: [D-54, D-56, D-85, D-86, D-89, D-95, D-102, D-103, D-108, D-112, D-113, D-114]
blocked_by_oq: []
acceptance:
  - "With #565 open in the design's window, three presses of Shift+Right and four of Shift+Up leave counterpoint its name. At any camera a Block of changed code has its name, if nothing covers it, wherever an outline 2 wide leaves room for it at 8 points; its outline is 3 wide wherever the name fits beside that, or doesn't fit beside 2 either"
  - "With #565 turned to every angle the camera allows, in steps of 5 degrees, no part of a Plate's name stands on a Block or on a higher Plate. A name whose place is taken stands at the other near corner of its sheet, and is left out if that is taken too. The accessibility tree has all three Plates either way. In the first view of #565 all three names are there in the design's window; in one 820 wide FILES is left out, since it would stand on a Block at either corner"
  - "The lowest Plate is called FUNCTIONS IN RUST AND TYPESCRIPT, and with no Block FUNCTIONS IN RUST AND TYPESCRIPT: NONE CHANGED; in the accessibility tree Functions in Rust and TypeScript, and with no Block Functions in Rust and TypeScript: none changed; in the line below the map Functions, as before. In a window 820 wide it is whole in the first view with and without a Block, in letters of 10, 9 or 8"
  - "With 5 problems a button, 5 problems in the repository, stands under the line of totals, which no longer says it, with the look of a button that isn't the main one, and with one it says 1 problem in the repository. Click, Return and Space open the diagnostics once, also with the key held down, and Close and Escape lead back with the focus on Diagnostics, as from there. With no problem there is no button. Tab goes from it to the list of Steps, and it comes into view when it gets the focus"
  - "Above the message of D-56 stands Send this to Claude in the Claude app:, and what Copy the message copies is D-56's message and nothing else"
  - "The row of a Step of code has its Package's name first and under it What changed: 1 file, +10 −14, in #565; its words in the accessibility tree are 1, counterpoint, What changed: 1 file, +10 −14, understood. The proof and The paper trail are as before, and the Narrator's tools still give the title What changed"
  - "Two Packages called @polyphony/motif-antiphon and @polyphony/motif-fugue can be told apart in the list of a window 820 wide with both Steps Understood: a name that is too long loses its start, with … in its place, and counts and ✓ understood are whole"
  - "In a Step with several changes the bar has a row under its buttons that is always there. With exactly one change shown it names it: a function's full name, or routed.rs, outside any function, or routed.rs, all of this file, in the words of the change's own row; a text that is too long loses its start. Otherwise it is empty and the accessibility tree has nothing of it. A screen reader says the name when it changes. A checkbox pressed in #565 at Step 1 stays where it is while the row fills. In a Step with one change there is no row"
tasks:
  - "The names on the map: Blocks, Plates and the Functions Plate"
  - "The steps pane: the problems button, the words above the message, the rows of the list"
  - "The bar: the name of the one change that is shown"
  - "The design page and the stored images"
---

## Intent
Someone who opens Orrery for the first time can read what is on the screen without being told what it means. The first test of the real window found seven places where a name was missing, covered or the same as its neighbour's, or where a sentence left you guessing. They are repaired before you walk #565 at HUMAN-04.

## Interface
None beyond D-112, which has the words and the rules.

## Notes
- Everything here was seen in the real program at a9adaaa, on Linux, with #565, #538 and #669 of Polyphony.
- **The names of Blocks.** `labels::of_blocks` takes twice the width of the outline from the room for the name. A changed Block has 3 and an untouched one 1, so with the map tilted low the changed ones lose their names first: `counterpoint` did after three presses of Shift+Right and four of Shift+Up, while untouched ones kept theirs. With 2 in place of 3, tried in the real window, it has its name in that view. A Block with a word above its name, such as `removed`, still loses both first.
- **The names of Plates.** With the map turned to the right, `FILES` stood on the Block `claims_for_call` of the Plate below. `is_on_a_higher_one` asks only for higher Plates, and only at the four corners of the text; the new name of the lowest Plate is three times as long, so a Block can stand under its middle.
- **The languages.** #669 changes Python functions, and the map said `FUNCTIONS: NONE`. The two languages stand in the words of the window. Whoever adds an Indexer changes them, and the story that does so names this file.
- **Problems.** They are those of both Snapshots, whether or not the Diff has the File (D-89). In #565 four of the five are in Files that it doesn't touch, so the count is no alarm. The diagnostics have each of them already (D-103).
- **The bar.** A row that came and went would move the checkbox you press (D-108), so it is always there. While the bar says `Reading the diff` the row has the change that will be shown.
- The checkbox that moved away after `Next change` (FU-0072) was found too, and APP-0005 has repaired it (D-108).
- **The list.** A Package with a scope, such as `@polyphony/`, is longer than its row once the Step is Understood, so the end of the name is what has to stay.
- The label that scrolls out of a long Narration (FU-0066) stays as it is: an explanation as long as the message asks for doesn't get there.
- The stored images change. Look at each one by eye.
- It is three pull requests: the map, the steps pane and the bar.

## Out of scope
What the map says about the current Step, and going between the map and the diff (APP-0010 and APP-0011). Reading more languages. Counting only the problems of Files in the Diff: that is a rule for the service. The message of D-56 itself.
