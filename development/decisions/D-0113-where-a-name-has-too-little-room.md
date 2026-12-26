### D-113 Where a name has too little room [ENGINEERING 2026-12-26]

**The name of a Plate** has letters of 10 points. While the whole map is in the pane it has 9 or 8 where the name is whole in the pane only then, and 10 again if it never is; the pane cuts it then. Zoomed in it always has 10, so that it doesn't change its size while the map moves. This goes for each corner by itself, and the corner is chosen after that: first the lower one, then the other. A smaller size is never used to free a taken place.

**A place is taken** where the text would lie on the outline of a Block or of the sheet of a higher Plate, also where a sheet hides that Block. The name can stand on its own sheet or on a lower one.

**In small windows** `FILES` is left out of the first view of #565, because it would stand on a Function at either corner. That is so 900 high from about 1,000 wide down, and 600 high at any width. The line below the map and the accessibility tree still say which Plate it is.

**A text that loses its start** keeps as many of its last characters as fit after `…`. In the narrowest pane that can be none. A character that stands as its number is there whole or not at all.

**The row that names the one change** above the diff is said by a screen reader when it changes, after the sentence above it.

Adds to D-112.

*Why:* The new name of the Functions Plate is three times as long as the old one, and the narrowest window leaves the map about 280 points. Asking only for the outlines gives the same answer as asking what is seen at 739 of 741 places on #565, and is one question less. No name was judged better than one on a Block (D-112).

*Way back:* Constants and conditions in `app::strata::labels` and `app::panels`. Nothing is stored.
