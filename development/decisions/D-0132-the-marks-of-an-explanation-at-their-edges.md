### D-132 The marks of an explanation at their edges [ENGINEERING 2026-12-26]

What the window does with a Narration where D-126 says nothing, or two things.

- **Blank lines at the start and the end** take no room and aren't told, though D-126 gives a run of them 14 whatever stands on either side. The first line is the first that isn't blank, and nothing has 4 above it as the first thing in the frame. Between two lines D-126 holds.
- **Blanks** are spaces and tabs. Any other, such as a no-break space, stands as its number (D-95), so a line that holds one isn't blank. Those between a mark such as `#` or `-` and its text don't show, however many there are. A tab elsewhere is four spaces, in a block too.
- **A mark with nothing after it**, `#` or `-` alone, is text.
- **A line that starts with blanks** is no headline, no label and no start of a block. Only an item may.
- **A number of more than nine digits**, `0` to `9`, starts no item.
- **A block** ends at a line of three backticks, with blanks after them or not. One without a line in it is shown as typed, both its lines, as a pair with nothing between is. The first line of a block that doesn't end is shown as typed, single backticks in it too.
- **The grey** has 8 free at the sides of a block and 6 above and below. In a line it has 3 at the sides of the code and round corners.

Adds to D-126, and narrows its words on blank lines.

*Why:* A text that ends with a line break would get an empty strip at the end of its frame. A crafted number of 3,900 digits would push the text of its item out of the frame; nine is what Markdown allows. The rest is the plainest choice that loses no letter.

*Way back:* `marks.rs` and `explanation.rs` in `app::panels`. Nothing stored changes.
