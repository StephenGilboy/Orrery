### D-70 A wider grid, and names on two lines [ENGINEERING 2026-12-24]

Packages stand five to a row, Files and Functions three. All in D-51's unit:

| Plate | Columns | Column | Row | Block |
| --- | --- | --- | --- | --- |
| Packages | 5 | 160 | 90 | 150 by 74 |
| Files | 3 | 800 / 3 | 90 | 800 / 3 - 12 by 74 |
| Functions | 3 | 800 / 3 | 122 | 800 / 3 - 12 by 106 |

A Package sits at column slot mod 5, row slot div 5. Every sheet is 800 wide and as deep as its own rows. A sheet lies above the next by its depth times tan 50° plus 70, so that none covers another from the window's first camera, 50 degrees up and 5 to the side. Heights are a quarter of D-34's, so between 0.75 and 30.

A name too long for one line (14 characters for a Package, 20 for the others) takes two, broken after the last `-`, `_`, `.` or `/` that fits. If the rest is still too long, it keeps its end, after an ellipsis. A scope that npm Packages share, such as `@polyphony/`, is left off unless two Packages would then have one name. “removed” has a line of its own. The full name stays beside it.

A Package says which Kinds of File changed in it, and is drawn as the first of code, tests and paper trail.

Amends D-34, D-51 and D-68. The order of Blocks, the slots and the ids stay.

*Why:* APP-0001 drew D-51 with real names, and none of its 51 labels fits its Block; 45 touch another, from every angle tried. Drawn this way, all 51 fit and none touch (`development/design/ui-spike.md`). The price is that heights tell less. A stored slot is a number, so no migration is needed.

*Way back:* Change the numbers. Positions are not stored.
