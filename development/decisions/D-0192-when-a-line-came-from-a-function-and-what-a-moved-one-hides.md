### D-192 When a line came from a Function, and what a moved one hides [ENGINEERING 2026-12-29]

D-183 says when a new Function comes from one of the base, and when something that isn't drawn changed in it. This settles what it leaves open.

**Where it comes from**

1. The lines of a Function are those that have a letter or a digit, of any script, and that it has in its signature or its body, by D-75. A comment among them is a line like any other. `_` is neither a letter nor a digit.
2. A line that the base has in a doc comment came from no Function, also if it stands in the body of the new one. It still counts for how many lines the new one has.
3. Of two that have as many of the lines and start on the same line, the outer one is it, and then the first by name.
4. Whether the old Function still has the lines goes by their text without the spaces at its ends. A line that only moved into a block is still there.
5. A File without Hunks has no origins (D-75), and texts that the Hunks don't fit are refused.

**Copies are rare.** D-183 names `shareable_link_with` as a copy, because `shareable_link` is still there. By its table it was moved: `shareable_link` has none of those lines any more and calls the new one. A line that stands twice in the head is unchanged only once, so a new Function is a copy only where the diff gives it the old lines and shows the old Function's as added.

**What a moved one hides.** Something that isn't drawn changed if no sheet, step, way or line of use differs, and one of these holds:

1. The own texts of the bodies differ, or the order of what goes in does (D-121, D-160).
2. A left-out call came or went.
3. All the code of the two, from the signature to the end, differs in more than the name. So `async`, `pub`, a bound, an attribute and a comment count, also the doc comment of a Function within it. The code is compared word by word and sign by sign, without the spaces and without a comma before a closing bracket. A word may differ where the one has its own name and the other its own. The own name is the last word of the qualified name, without the `#2` of a second one.

This can say too much: for what else a formatter adds, such as a `;` in a Type; for what stands on the same line before or behind the Function; for a name that the code doesn't have as the Indexer does; and for a Function that names itself, in a left-out call or without one.

It says nothing of three things where only the third rule looks, which is outside the bodies and the defaults, and in comments: other spaces within a text in quotes, a comma before a closing bracket, and a word that is the own name in both. Nor does it say anything of other spaces within the text of a page in TSX, which isn't in quotes. A browser shows the two alike by default.

Two more go unsaid in bodies, because their own texts are the same as well: a line end that ends a statement, as in TypeScript's `return` with `g(a);` on the next line against `return g(a);`, and the last comma in the brackets of a macro, `v![a,]` against `v![a]`. And an attribute above the doc comment is no part of the Function (D-66).

It is only asked if both could be taken apart. Otherwise nobody knows (D-176).

*Why:* A changed Function must never look unchanged (D-121), so where the two can't both be had it says too much. What was measured: the rule finds 46 new Functions outside tests in the 250 commits of Polyphony up to 42634600. All 42 of D-183 are among them, and four methods of TypeScript that its rough script couldn't see. Each was read by hand, and `moved from` is right for all 46. None is a copy; in Files of tests there are two. Three of the 46 hide a change by the third rule, an `export` twice and a `pub(crate)`.

*Way back:* One module in `core::change` and one in `core::inside::compare`. Nothing is stored.
