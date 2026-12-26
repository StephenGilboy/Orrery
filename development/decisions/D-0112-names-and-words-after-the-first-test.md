### D-112 Names and words after the first test of the window [ENGINEERING 2026-12-26]

**The name before the outline.** Where the name of a Block of changed code doesn't fit at 8 points, its outline is 2 wide instead of 3, if the name fits then. It is never narrower, so that it still looks changed. A name that something covers changes nothing.

**The name of a Plate** never stands on a Block, on any Plate, nor on a higher Plate. If it would, it goes to the other near corner of its sheet, and if it would there too, it is left out.

**The Functions Plate** is called `FUNCTIONS IN RUST AND TYPESCRIPT` on the map and `Functions in Rust and TypeScript` in the accessibility tree, with `: NONE CHANGED` and `: none changed` after it if it has no Block. In the line below the map it stays `Functions`.

**The problems** have a button of their own under the totals, `5 problems in the repository`, which opens the diagnostics. It isn't orange. Tab reaches it before the list of Steps, which stands below it and has the focus at first as before.

**No explanation yet.** Between that line and the message stands `Send this to Claude in the Claude app:`. The message is the one of D-56, unchanged, and only that is copied.

**A Step of code in the list** has the name of its Package in its first line, and `What changed: ` and the counts in its second. A name that is too long loses its start.

**The bar above the diff** has a row under its buttons in a Step with several changes, which names the change if only one is shown. Otherwise the row is empty, so that nothing below it moves.

Adds to D-56, D-85, D-86, D-102 and D-103. Changes D-85, where the group was `Functions`, and D-95, where the Package's name began the second line of a row and Tab went to the list first.

*Why:* All seven were found by driving the real window (APP-0009). On the map the changed Blocks lost their names before the untouched ones, though they are what you came for; an outline 2 wide gave `counterpoint` its name back. `FUNCTIONS: NONE` stood above a change to Python functions and reads as if none had changed. The languages are always there and not only where a File wasn't read, since telling which Files have functions in other languages would take a rule and a list. A File in Rust or TypeScript that couldn't be read is among the problems. The problems count what couldn't be read in the whole Repository, so an orange number beside the totals looks like something wrong with the pull request. In #538 five Steps in a row had the same title, and the names of its Packages differ at their ends.

*Way back:* Each is one place in `app::strata` or `app::panels`. Nothing is stored.
