### D-137 Where everything above a Function stands [ENGINEERING 2026-12-26]

Every open thing has a floor of 100 by 60 in units of its own (D-122). It lies in the thing it belongs to, 1.5% in from the left and the back edge and 97% of its size. All places are made once for a Pull request, from both Commits together, so nothing moves between before and after.

**What is drawn.** What counts as a test is D-68's, so every Function in a File of tests is one. Every group of D-124. In it, every File that has a Function that isn't a test, in either Commit, and every File that the Pull request changes. In a File, every Function that isn't a test, and every one that changed. A File of tests that didn't change, and a File without Functions that didn't change, aren't drawn. An Application says how many of each it leaves out, and a File how many tests.

**On the System's floor** each group has a slot, kept in the slot table under the System as its parent, so that the slots of slice 1a's Packages, which have none, don't count. New ones take the lowest free slots, in the order in which D-124 gives them. The floor has 5 columns and 3 rows, so cells of 20 by 20, and slots 0 to 14 fill it row by row from the back left. If the highest slot is 15 or more, the floor has 10 by 6 cells, and past 59 it has 15 by 9, and so on, with everything smaller by the same measure. The cells of the smaller floor stay in the back left corner with the slots they had, and the slots after them fill the other cells row by row. So an Application always has the same neighbours. A cube is 15 by 9, 2.5 from the left and 6 from the back of its cell. Its height is 1.2, and up to 3.3 more by its lines of code as a share of those of the largest group.

**On an Application's floor** the Files stand in the order of their paths, on the area of their Package. Areas share the rectangle from (1, 1), 98 by 58, by the number of drawn Files plus one, but at least a tenth of what the Application has in all, in the order of their folders. To share it, the list is cut in two where the halves are nearest to equal, the first of two such places, and the rectangle with it: across if 0.8 of its width is more than its depth, else along. The same is done with each half until one Package is left. An area is 0.3 in from its share on all sides. The Files have what is left of the share after 1 at the left, the right and the front, and 4 at the back for the name, but none of these is more than a fifth of the side of the share it is taken from. With one Package there is no area and no name, and the Files have 1 on all sides.

**On a File's floor** its Functions stand in the order of the code, on the rectangle from (1, 2), 98 by 56. Those that only the base has stand behind the one that they stood behind there.

**Rows.** For *n* things on *w* by *d*: with *c* columns there are *r* = *n* / *c* rows, rounded up, and *u* is the smaller of *w* / 100*c* and *d* / 100*r*. The *c* with the largest *u* is taken, the smallest of several. A thing is 78*u* wide, but at most 20 for a File and 17 for a Function, and 0.6 of that deep. A cell is *w* / *c* wide, but at most 1.6 times the thing, and *d* / *r* deep. The thing stands in the middle of its width, at its back edge; the room in front is for its name.

**Heights.** A File is 0.03 of its width high. A Function is 0.06 of its width, and up to 0.14 more, reached at 80 lines. Lines are those of the head, or of the base if only that has it.

**Inside a Function** D-122 holds, with four changes. Up to six steps stand in one row, of at least 3 columns; for more, D-122's rule for the columns goes on, and there are as many rows as the steps need, also if that is one. A symbol is 0.6 as deep as it is wide, as large as fits in 70% of its cell each way, and in the middle of it. A sheet at the side takes the middle 52% of its share and is at most 9 deep. Sheets are 2 high in units of the floor, a diamond 0.2 of its width and every other symbol 0.3. So the 5 steps of `claims_for_routed` before and after are one row, read from what goes in to what comes out.

Amends D-122, which was open to change until Stephen had walked #565. Takes the place of D-51, D-68 and D-70 once Strata goes, but for the ids of D-68 and what it counts as a test. Adds to D-61.

*Why:* The arrangement is that of the trial that Stephen liked, and most numbers are too. A row of steps reads as one line there, where three columns would have broken it after the third. Some things differ. Tall cubes stood in the back row, put there by hand; with slots a tall one can stand anywhere, so cubes and Functions are lower here and rows a little further apart, or they would hide the names behind them. The room for the steps is D-122's. The slots keep an Application's place, which the trial had by hand. Files go by path and not by size, because then a File that grows moves nothing, and a new one moves only what comes after it in its Package, and at times the size of the areas. Tests and documents that changed are there, which the trial left out. At bafd109, the Application with most Files has 78 without tests and the File with most Functions 109; half of the Files have 6 or fewer.

A slot for each File would keep it in its place for ever. It would also leave holes, put related Files apart, and fill the state file with thousands of rows.

*Way back:* Numbers and one module in the Core. Only the slots of the groups are stored.

**Amended by D-161** (2026-12-28): one row for up to six steps holds inside steps and in bands too, in “Inside a Function”.

**Amended by D-174** (2026-12-28): only the first 500 inputs have a place, and they share the side of the floor.

**Amended by D-177** (2026-12-28): around each band 0.6 units of the floor are free.
