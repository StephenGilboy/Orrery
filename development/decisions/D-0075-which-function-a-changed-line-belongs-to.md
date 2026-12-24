### D-75 Which Function a changed line belongs to [ENGINEERING 2026-12-24]

**A line is in a Function** if it is in its doc, its signature or its body. A line between those parts, or an attribute above the doc comment, is not. Of several Functions that hold a line, the innermost has it: the one that starts last; of those, the one that ends first; of those, the last by name. A line in no Function stays with its File.

**What happened to a Function that both Commits have** is the strongest part of it in which a line changed on either side: signature, then body, then doc (D-47). If it has a body and no signature on either side, a change outside its doc is a body change, whichever side that is.

**A Function that only one Commit has** is added or removed, also when none of its lines changed. So each method of a renamed `impl` is one removed and one added with +0 −0, and the `impl` line stays with the File.

**A File with no Hunks** gives no Function change, whatever Functions its two sides have.

Adds to D-17, D-44 and D-47.

*Why:* The totals equal git's only if every changed line counts exactly once, and two Functions can share a line without one being inside the other, as in `} fn g() {`. When a Function on one line becomes a block, its signature can't be told from its body on the old side, and D-47 found that body is right more often. The methods of a renamed `impl` do have other names, and D-47 leaves renames as they are until open question 7. A File without Hunks has the same bytes on both sides, or one side that is not text. If the Functions differ all the same, it is because one side was not read, and calling them added or removed would be false.

*Way back:* Nothing here is stored. Change it in `core::change::functions` alone.
