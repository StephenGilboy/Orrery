### D-111 The map and the diff follow each other [ENGINEERING 2026-12-26]

Each is the plainest choice, for you to change once you have used it.

**In the current Step** are its Files, their Functions and the Packages they are in. Each of their Blocks has the Step's number on its corner, on all three Plates. A Block of changed code that is in the Step has the filled look of a change. One that isn't keeps the outline of a change, 3 wide, but has the top and the letters of an untouched Block, so it is still seen as changed. Tests, paper trail and removed Blocks look the same in every Step and have the number or not.

**Hidden is another thing.** You left a hidden change out yourself, and it is always one of the current Step. It keeps its look of D-73: darker, a dim dotted outline and the word “hidden”. It has the number too. So a hidden Block has a word and a number, and one of another Step neither.

**A Function of which only the doc comment changed** has the word “comment” above its name, and an outline 1.5 wide if it is code. Where word and name don't fit together the name stands alone. A hidden one says “hidden” only.

**In words** a Block of the Step ends with `, in this step` on every Plate, after `, hidden`.

**From the map to the diff.** When you select a Function of the current Step, its first line goes to the top of the diff, as with `Next change`. For a File it is its path. A hidden change stays hidden, and its row goes to the top. That row, or the path, has a bar at its left for as long as its Block is selected, since a short diff doesn't move. Selecting anything else leaves the diff where it is.

**Return or a double click** on a Function of another Step moves the Marker to it, as it does for a File. What you chose stays selected and its lines come to the top.

**From the diff to the map.** `Next change` and `Previous change` select the Block of the change they go to, or that of the File for lines outside any function. Nothing else in the diff changes the selection.

**When the Marker moves**, the selection stays if it is on a File or a Function of the new Step, and goes to its first File otherwise. If it wasn't you who moved it from the map, the diff starts at its top.

**The legend** has `code changed, in this step` and `code changed, in another step` in place of `code changed`, and goes on in another row where one is too short.

Adds to D-54, D-73, D-85 and D-102. Changes D-85, where only Files had the number and only a File of the Step kept the selection, and D-106, where Return on a Function did nothing.

*Why:* The first test of the real window found the two panes side by side with nothing between them, and a map that looks the same in every Step. The filled top is what the eye finds first, so it goes to what you are reading. A changed Block that isn't being read is still part of the picture you take away, so it isn't dimmed like a hidden one. Each difference is told without colour: by the number, a word or the style of a line. If selecting showed a hidden change, moving over the map with the arrows would undo your choice.

*Way back:* All of it is in `app::strata`, `app::panels` and `app::shell`. Nothing is stored.
