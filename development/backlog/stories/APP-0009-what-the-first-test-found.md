---
id: APP-0009
context: app
epic: APP
title: What the first test of the window found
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
decisions: [D-54, D-56, D-85, D-86, D-89, D-95, D-102, D-103, D-108, D-112]
blocked_by_oq: []
acceptance:
  - "Two Blocks of one size and one name, seen from one camera, both have their name or neither has, if one changed and the other didn't: at every turn from -45 to 45 degrees and every tilt from 20 to 80, in steps of 5. Where the name of the changed one fits with its outline 3 wide, the outline is 3 wide"
  - "With #565 turned to every angle the camera allows, in steps of 5 degrees, no name of a Plate stands on a Block or on a higher Plate; a name whose place is taken stands at the other end of its sheet, and if that is taken too it is left out. The accessibility tree has all three Plates either way"
  - "The lowest Plate is called FUNCTIONS IN RUST AND TYPESCRIPT, and with no Block FUNCTIONS IN RUST AND TYPESCRIPT: NONE; below the map it is Functions as before, and in the accessibility tree Functions in Rust and TypeScript, or Functions in Rust and TypeScript: none"
  - "With 5 problems a button, 5 problems in the repository, stands under the totals in the colours of a button that isn't the main one, and with one it says 1 problem in the repository. Click, Return and Space open the diagnostics, and Close leads back with the focus on it. With no problem there is no button"
  - "Above the message of D-56 stands Send this to Claude in the Claude app:, and what Copy the message copies is D-56's message and nothing else"
  - "In #538 the first five Steps have five different first lines, such as What changed in counterpoint, with 1 file, +10 -14 under it; a name that is too long is cut and the counts never are. The proof and The paper trail are as before, and get_step and the other tools still give the title What changed"
  - "In a Step with several changes of which exactly one is shown, the bar names it in a row of its own under the buttons: its full name, or the File's name and outside any function; a name that is too long loses its start. With none or several shown the row is not there. The buttons stand in the same place either way, and the line at the top of the diff stays at its top"
  - "Tab goes from the list of Steps to the problems button, then to Copy the message if it is there, then to Back; a key held down counts once on the new button"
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
- **The names of Blocks.** `labels::of_blocks` takes twice the width of the outline from the room for the name. A changed Block has 3 and an untouched one 1, so with the map tilted low the changed ones lose their names first: `counterpoint` did after three presses of Shift+Right and four of Shift+Up, while untouched ones kept theirs. Nobody has tried whether an outline 1 wide gives `counterpoint` its name back in that view; the line of acceptance compares two alike Blocks instead.
- **The names of Plates.** With the map turned to the right, `FILES` stood on the Block `claims_for_call` of the Plate below. `is_on_a_higher_one` asks only for higher Plates.
- **The languages.** #669 changes Python functions, and the map said `FUNCTIONS: NONE`. The two languages stand in the words of the window. Whoever adds an Indexer changes them, and the story that does so names this file.
- **Problems.** They are those of both Snapshots, whether or not the Diff has the File (D-89). In #565 four of the five are in Files that it doesn't touch, so the count is no alarm. The diagnostics have each of them already (D-103).
- **The bar.** A row that comes and goes above the diff moves what is below it. D-108 is about the same trap: what you press must not move away from under the pointer.
- The checkbox that moved away after `Next change` (FU-0072) was found too, and APP-0005 has repaired it (D-108).
- The label that scrolls out of a long Narration (FU-0066) stays as it is: an explanation as long as the message asks for doesn't get there.
- The stored images change. Look at each one by eye.
- The guess is two pull requests: the map, then the panes.

## Out of scope
What the map says about the current Step, and going between the map and the diff (APP-0010). Reading more languages. Counting only the problems of Files in the Diff: that is a rule for the service. The message of D-56 itself.
