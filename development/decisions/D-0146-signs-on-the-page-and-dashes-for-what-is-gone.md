### D-146 Signs on the page, and dashes for what is gone [ENGINEERING 2026-12-27]

What D-129 leaves open or what the new map (D-138) has decided since.

**The page of a File** has the sign that it has on the new map: lines for code, a tick for tests, `¶` for paper trail. The signs are `#4A5565` and the folded corner is `#9AA1AA`.

**What is gone** has a dashed outline and no fill: the block of a removed Function and the page of a deleted File. On the new map too a dashed outline means that something isn't in the version you look at.

**Orange** is in none of these pictures. It means only that something was changed.

**Where they stand.** A picture is on the first row of a name or a path. What doesn't fit there, what happened to it, and that a File was read in part begin under the first letter of the name. The lines outside every Function have no picture, and their words begin where one would stand. In the bar above the diff the picture stands before the name too.

**The words belong to the change.** A click on them switches it, as one on its name does, and the bar of what is selected on the map stands beside them too.

**In words.** `file` and `function` stand before the name in the bar and before the path that describes a checkbox as well, for the picture isn't in the accessibility tree there either. After a name our words begin with a small letter: `function claims_for_routed, its code changed, +3 −8`. In a row of their own they keep the capital, in the tree too: `New file`, `Moved from old/path.rs`, `Rest of the file, +1 −0`.

Adds to D-129, and changes its words for a screen reader where they stand alone, and its dashless outline of a removed Function.

*Why:* The new map takes the place of this one soon, and the diff stays beside it. If a page with a tick means tests on the one, it should on the other. At 16 wide the three signs can be told apart, with one pixel a point and with two. Without the dashes the only thing that tells a removed Function from others would be that it has no fill.

*Not seen by Stephen yet:* he was sent a sketch of the signs on the new map and hasn't answered.

*Way back:* The pictures and their signs are one file, `look/pictures.rs`, and the words another, `look/words.rs`, both in `app` and not in `app::panels`, as D-129 has it. Nothing is stored.

**Amended by D-183** (2026-12-28): the words for a new Function whose code mostly comes from another one.
