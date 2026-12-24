### D-70 A wider grid, and names on two lines [ENGINEERING 2026-12-24]

Packages stand five to a row, Files and Functions three. All in D-51's unit:

| Plate | Columns | Column | Row | Block |
| --- | --- | --- | --- | --- |
| Packages | 5 | 160 | 90 | 150 by 74 |
| Files | 3 | 800 / 3 | 90 | 800 / 3 - 12 by 74 |
| Functions | 3 | 800 / 3 | 122 | 800 / 3 - 12 by 106 |

A Package sits at column slot mod 5, row slot div 5. Sheets still start at (-10, -10), and the Functions sheet still lies at height 0. Every sheet is 800 wide and as deep as its own rows; one with no Block is one row deep. A sheet lies above the next by its own depth times tan 50° plus 70. Seen from the window's first camera, 50 degrees up and 5 to the side, no sheet of #565 covers the next. With many rows the perspective may bring one in front of another, and then APP-0002 moves the camera back. Heights are a quarter of D-34's, so between 0.75 and 30.

A name too long for one line (14 characters for a Package, 20 for the others) takes two, broken after the last joint (`-`, `_`, `.` or `/`) that fits in the first line, or at the full length if none does. If the rest is still too long, the second line is an ellipsis and the end of the rest, as long as fits with the ellipsis counted, and then without what stands before its first joint, and that joint, if it has one. So a name that ends in `_the_routed_motifs` ends in `…the_routed_motifs`. A scope that two or more npm Packages share, such as `@polyphony/`, is left off each of their names. Only a name that would then equal another Package's keeps it, with the scope as its first line: `@polyphony/counterpoint`, because a crate is called `counterpoint`. The other names go without it all the same. On a Functions Block “removed” has a line of its own above the name. How a Package or a File with a name on two lines says it, on its shallower Block, is APP-0002's to draw. The full name stays beside it.

A Package says which Kinds of File changed in it, and is drawn as the first of code, tests and paper trail. A Removed Package stays Removed, and is drawn so.

Amends D-34, D-51 and D-68, and settles what D-71 left open. APP-0002 waits until the code follows. The order of Blocks, the slots and the ids stay.

*Why:* APP-0001 drew D-51 with real names, and none of its 51 labels fits its Block; 45 to 48 touch another, at every angle tried. Drawn this way, all 51 fit and none touch (`development/design/ui-spike.md`). Stephen has seen it and likes it. The price is that heights tell less, and that a sheet's height now depends on how many rows it and the sheets between it and the bottom have, so it can change with the Diff. A stored slot is a number, so no migration is needed.

*Way back:* Change the numbers. Positions are not stored.
