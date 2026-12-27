### D-111 The map and the diff follow each other [ENGINEERING 2026-12-26]

Each is the plainest choice, for you to change once you have used it. APP-0010 builds the first part, APP-0011 the second.

**In the current Step** are its Files, their Functions and the Packages they are in. Each of their Blocks has the Step's number on its corner, on all three Plates.

**Changed code** is filled only where you are reading it. A File or a Function of the Step has the look of a change as before, and so has a Package if the Step has changed code of it. Anywhere else a Block of changed code keeps its outline of a change, but has the top and the letters of an untouched Block. Tests, paper trail and removed Blocks look the same in every Step, and have the number or not.

**Hidden is another thing.** You left a hidden change out yourself, and it is always one of the current Step. It keeps its look of D-73: darker, a dim dotted outline and the word “hidden”. It has the number too. A Block of another Step has no number, no dots and never that word.

**A Function of code of which only the doc comment changed** has the word “comment” above its name, and an outline of long dashes, 8 and 3, in the colour of a change, in every Step. Where word and name don't fit together, even with the narrower outline of D-112, the name stands alone. A test, a removed Function and a hidden one keep their own look; the words below the map say `doc comment changed` of all but the removed.

**In words** a Block of the Step ends with `, in this step` on every Plate, after `, hidden`.

**The legend** has `code changed, in this step` and `code changed, in another step` in place of `code changed`, and goes on in another row where one is too short.

**From the map to the diff.** When you select a Function of the current Step, its first line goes to the top of the diff, as with `Next change`. For a File it is its path. A hidden change stays hidden, and its row goes to the top. Return, or a click on the selected Block, does it again. That row, or the path, has a bar at its left for as long as its Block is selected, since a short diff doesn't move, and `, selected on the map` after its words in the accessibility tree. Selecting anything else leaves the diff where it is.

**Return or a double click** on a Function of another Step moves the Marker to it, as it does for a File. What you chose stays selected and its lines come to the top. If the move is refused or dropped, or the Marker goes to another Step first, that is forgotten, and the diff of whatever Step comes starts at its top.

**From the diff to the map.** `Next change` and `Previous change` select the Block of the change they go to, or that of the File for lines outside any function. They go by what is shown, as before, and not by what is selected. Nothing else in the diff changes the selection.

**When the Marker moves**, the selection stays if it is on a File or a Function of the new Step, and goes to its first File otherwise. If it wasn't you who moved it from the map, the diff starts at its top.

Adds to D-54, D-73, D-85 and D-102. Changes D-85, where only Files had the number and only a File of the Step kept the selection, and D-106, where Return on a Function, or on a File of the current Step, did nothing.

*Why:* The first test of the real window found the two panes side by side with nothing between them, and a map that looks the same in every Step. The filled top is what the eye finds first, so it goes to the code you are reading. A changed Block that you aren't reading is still part of the picture you take away, so it isn't dimmed like a hidden one. Each difference is told without colour too: by the number, a word or the style of a line. If selecting showed a hidden change, moving over the map with the arrows would undo your choice.

**A departure from the board.** On the Phase 1 board every Block of changed code is filled, in every Step. Stephen hasn't seen the new look in the window yet. He has a mock-up of it on #565 and hasn't answered.

*Way back:* To fill every Block of changed code again, give changed code of another Step the look of a change in `app::strata::looks` and take its entry out of the legend. The numbers, the word and the links between the panes stay as they are. Everything else is in `app::strata`, `app::panels` and `app::shell`. Nothing is stored.

**Changed by D-152** (2026-12-27): a change that is folded, as hidden is called since D-130, opens when you click it on the map or press Return on it. The arrow keys leave it folded.
