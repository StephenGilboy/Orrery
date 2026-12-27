### D-148 How folding behaves at its edges [ENGINEERING 2026-12-27]

What D-130 leaves open. Each is the plainest choice, for you to change once you have used it.

**A File.** Its path has its number of lines at the right, open or folded. A File whose lines aren't counted, such as a binary one, has none there and no arrow. A folded File keeps the sentence that Orrery couldn't read all of its code (D-143), since folded lines count as being there. A click on `All of this file` folds the File, because those words are its only change (D-146).

**No line of it changed** stands under an open change that adds no line and removes none, with `Whole file` on or off. Where lines are missing because of a limit, that is said, and this isn't.

**The bar.** `Fold all` is dim when all changes are folded, and `Unfold all` when none is. `Fold all` folds the changes in a folded File too, so they are folded when you open it. If a File is folded with an open change in it, and all else is folded, `Fold all` could still do that and is dim all the same, since nothing you see would change.

**Where the diff goes.** An arrow, `Fold all` and `Unfold all` call off where it was going, as a checkbox and `Show all` did (D-117). `Next change` to a change without a line brings its row to the top, and no longer the path of its File. The path of a folded File has the bar of what is selected on the map if that is a Function in it, and `, selected on the map` after its words.

**Your place.** A line is remembered with the change it stands under. If that change is folded its row stands in for the line, and if the File is folded its path does. Nothing else does: not the same line under another change, nor the next line of the File, which could be one of a change far away. Opened again, the line is back. A line that isn't there for another reason gives way to the next one of its File by number. With `Whole file` on no line stands under a change, and all is as D-102 has it.

**Room.** With `Whole file` off nothing is read again when you fold, so folding the first Files makes no room for those beyond the limit of D-94. With it on it does, and it always does for the limit of the window (D-95).

Adds to D-130, and departs from its “dim where it does nothing” in the one case above. Changes D-94, D-102 and D-117 as said.

*Why:* D-130 was written before a change had two rows (D-146), and before a File said that it was read in part. By change the lines of a File aren't in the order of their numbers, so “the next line” can be anywhere.

*Way back:* All of it is in `app::panels`. Nothing is stored.

**Changed by D-152** (2026-12-27): a click on a Function in a folded File opens both, so the path of the File has the mark of what is selected on the map only after an arrow key, or if you fold the File afterwards.
