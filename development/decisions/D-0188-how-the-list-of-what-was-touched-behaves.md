### D-188 How the list of what was touched behaves [ENGINEERING 2026-12-28]

What D-181 and D-187 leave open for the list in the window:

1. **`(root)`** that has no changed File and that none left is a row, `not touched`, without a dot, lines or an arrow.
2. **Files that left a Package** are named after what happened to it: `changed, 2 files moved out`, `removed, 1 file moved out`. Where they went stands at their own rows, `moved from …`.
3. **A comma in a name** stands as its number, `[U+002C]`, in the line `Not touched: …` and in what a reader hears of a row, as a line break does (D-95). Elsewhere it is a comma.
4. **How far in a row stands.** `(root)` and the Packages directly in the Repository stand at the edge, and those of a folder one step further in. So `(root)`, which comes last, doesn't look like one of the last folder's. For a reader every Package is of the first level, since it stands in no other row.
5. **What gives way in a narrow pane.** The lines stay whole. An old path, or the name in the manifest, goes first: it has what a whole name leaves, is cut to no less than 40 and then gone, so that `moved from …` is `moved`. Then goes the number of Files, and then the word for what happened, each when the name would have less than 100 with it, or less than it needs if that is less. The name gets the rest and loses its start (D-113). Once anything was cut, the pointer on the row shows all of it.
6. **Selecting.** Up and Down pass over headings and lines of text, and Page Up and Page Down go a page further. Nothing is selected at first; Up or Down then selects the first row of the Step. If the selected row is closed away, the nearest one around it is selected. `Next change` selects the row that it marks.
7. **The mark** and what brings a row into view go to the nearest row that is there: that of the Function, of its File, of its Package. A Function in a File of tests has none, and neither has one beyond the limits. Bringing a row into view opens what is around it, and that isn't an opening of yours.
8. **The words of the mark** in the diff are `, the one you went to`, in place of `, shown on the map` (D-158), since the row is in the list or on the map, whichever is there.
9. **`Go to step N`** stands on a File and a Function of another Step alone. The row that you pressed it at is still selected afterwards, and in view.
10. **While the map has the room of the list** it follows the Marker. When you go to it, it goes into what the diff was last led to, and on the way back the row of that is selected.
11. **What is left out.** `140 more functions` is of the Step that its File is of, with its tint. The heading of a folder of which nothing has room isn't there either, and counts among those that are not shown.

Adds to D-181 and D-187, changes D-158 in the words of the mark.

*Why:* `Not touched: a, b` has to be two Packages and never one. A Package with a dot and no File under it needs its reason beside it (FU-0175). The rest are the plainest choices, for Stephen to change once the list has been used.

*Way back:* All of it is in `app::touched` and `app::shell::window`. Nothing is stored.

**Amended by D-199** (2026-12-29): a cut heading and a cut `Not touched: …` stand whole at the pointer too, a cut row also for who uses keys (point 5), and the map doesn't follow the Marker any more (point 10).
