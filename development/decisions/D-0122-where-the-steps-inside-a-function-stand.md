### D-122 Where the steps inside a Function stand [ENGINEERING 2026-12-26]

**Open to change.** Stephen hasn't walked #565 yet, and this is about what he will look at. His notes may change it before CORE-0012 is built.

**The room.** An open cube has a floor of 100 by 60 in units of its own, and whatever is inside is placed on that. So a level can be laid out without knowing how deep it is.

**On the floor** of a Function, from left to right: what goes in, 12 wide; the steps, 72 wide; what comes out, 12 wide. Between them lie 2. The sheets of a column share its 60 equally, in the order of the code, and each takes the full 12 and the middle 70% of its share.

**The steps** stand in rows, read like text, left to right and then from the back to the front. For *n* steps on an area *w* wide and *d* deep there are *c* columns, with *c* the square root of *n* · *w* / *d* rounded up, and at least 3; and as many rows as they need, at least 2 on a floor and 1 in a band. All cells are the same size, and a symbol takes the middle 70% of its cell each way. On a Function's floor the 5 steps of `claims_for_routed` before and after are 3 columns by 2 rows, and the 139 of `grantsPage` are 13 by 11.

**Heights** are one for each symbol and say nothing about size: sheets 2, diamonds 4, all others 6, in units of the floor.

**A step that has steps inside** opens like a Function. Without sheets, its steps have all 100 of the width. A diamond's floor has a band for each way, 100 wide, from back to front in the order of the code, all equally deep. The left 12 of a band hold its answer, then come 2, then the steps in the other 86. A diamond with steps inside its condition has a band for them before the others, called `asked`. If there would be more than eight bands, the first seven are shown and an eighth says how many more there are; the steps in those have no place.

**Before and after** have one arrangement, made from the list of D-121, and the lines of what is used go with it. A step only in the base keeps its place when the head is shown, and the other way round.

*Why:* It is the arrangement that Stephen chose in the pictures for D-80, made into a rule that needs no taste for each Function. One size of cell on a floor keeps the names in line. The rows fit the numbers in D-119: 99 of 100 Functions have at most 22 steps at their first level, which is six columns by four rows.

*Way back:* Numbers and one function in the Core. Nothing about the inside of a Function is in the slot table.

**Amended by D-161** (2026-12-28): which steps have a floor, how the band of a condition counts, and what the last band says, in “A step that has steps inside”.
