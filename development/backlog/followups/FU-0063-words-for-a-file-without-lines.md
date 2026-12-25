---
id: FU-0063
picked_up_by: "APP-0003"
status: "done"
---

The diff query gives a File without lines for one of eight reasons, and each needs words (SVC-0005). Seven are `NoHunks`, from the Core: `Binary`, `TooLarge`, `Link`, `Submodule`, `Renamed` (moved with the same text; its mode may have changed), `Mode` (only its mode changed) and `Empty` (added or deleted with nothing in it).

The eighth is `TooMuch`. The File has Hunks, and its lines aren't given because those before it used up what one answer may hold (D-94). Its changes are there, with their counts. So the window has to say that lines are missing, and not that there are none.

APP-0006 comes after it: hiding the changes of the first Files makes room, and the next answer then has lines for later ones. A File with every change hidden has an empty list of runs, which is none of the eight.
