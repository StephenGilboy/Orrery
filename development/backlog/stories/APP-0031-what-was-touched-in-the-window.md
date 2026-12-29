---
id: APP-0031
context: app
epic: APP
title: A list of what was touched, where the big map stood
status: done
type: shell
wave: 26
branch: story/APP-0031-what-was-touched-in-the-window
model_tier: mid
paths:
  - "crates/app/src/touched/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/zoom/**"
  - "crates/app/src/look/**"
  - "crates/app/src/lib.rs"
  - "crates/app/tests/**"
  - "crates/app/examples/**"
  - "development/design/**"
depends_on: [SVC-0014, APP-0023]
decisions: [D-94, D-95, D-112, D-117, D-146, D-152, D-158, D-181, D-187, D-188, D-191]
blocked_by_oq: []
acceptance:
  - "With a Pull request open, the list of D-181 stands where the map of the System stood, with every Package touched or named as not touched; until APP-0032 a button above it, Map, puts the map there as it is today, and What was touched above the map goes back; of 51 Packages of a folder that were not touched the last is counted, and 1 more"
  - "For the Steps of a built Pull request with the Files and Functions of #538, in a window of 1440 by 900, in each Step the rows from its first Package to its last File or Function are in view without scrolling: 19 in step 1, 34 in step 4 and 34 in step 7"
  - "When another Step comes, its rows are open, tinted and in view, those that only the last Step had opened are closed, and what you opened or closed yourself stays, but for the rows of the Step that comes, which open"
  - "A press on a File or a Function of the current Step brings its lines to the top of the diff and opens what is folded there; on one of another Step it selects the row, and Go to step N there moves the Marker and brings the lines, or if it is refused the row stays selected and the list where it is"
  - "Next change marks the row of that change and brings it into view, and the focus stays in the diff"
  - "Everything a pointer can do is done with the keys of D-181, and a reader hears each row of the tree with its kind, name, what happened, lines, Step and whether it is open"
  - "A Repository without a workspace shows (root) and no line of what wasn't touched"
  - "(root) that has no changed File and lost none is not touched, and a Package that Files left says so after what happened to it: removed, 1 file moved out"
  - "A Package whose name has a comma, a line break or marks that turn text around is one name, in its row and among those that weren't touched, shown as D-95 has it"
  - "Of 501 Functions in a File and of 2,001 rows the last is counted in words, 1 more function and 1 more is not shown, a Step's rows are the last to be left out, and a frame with 2,000 rows and names of 1,000 letters takes at most 8 ms on the Mac mini"
tasks:
  - "The rows and what is open"
  - "The list and the diff lead to each other"
  - "Keys and the reader"
  - "The button to the map, until APP-0032"
---

## Intent
You see at a glance which parts of the Repository a Pull request touched, and get to a Function by its name and not by looking for it.

## Interface
The list of SVC-0014, from the state that the window has. The rows are made in one place from its answer, the current Step and what you opened, and tested without a window.

## Notes
- Stephen used the trial of the list and had nothing against it so far. If that changes, so does this story.
- The button `Map` is there so that a Function's own map can be reached all the while. APP-0032 takes it away.
- The plan compares the stored pictures of the window with the trial. The trial has everything open; D-181 says why this list hasn't.
- Try it on #538, #565, #710 and on a pull request of Orrery itself before the review.

## Out of scope
The button for a Function's map and the way back (APP-0032). `moved from` (SVC-0015). Searching the list.
