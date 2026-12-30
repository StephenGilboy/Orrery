### D-174 How the inside of a Function is drawn [ENGINEERING 2026-12-28]

What stands on a Function's floor is a *part* here: what goes in, a step, or what comes out.

**What says that something changed.** The Core works it out, and the app draws it.

| What happened to a part | Its sign |
| --- | --- |
| It came, went or changed itself | An orange outline, dashed if the shown Commit lacks it |
| Both Commits have it, and in it a step or a way came, went or changed, or the last band of a diamond at any depth says that something did (D-161), or a step in it uses something that only one Commit has | A pin |
| Both Commits have it, it is the same, and it uses something that only one Commit has | A pin |

The one that uses has the sign, and not what it uses. A pin is there whichever Commit is shown, so also in After if a line was only taken away. A part can have an outline and the pin of the second row. A pin here has no number. A step that only one Commit has needs none.

**Shapes.** What goes in and out is a slanted sheet. A step is a cube, a diamond, a funnel, a hexagon or a wedge. A cube and a funnel have the same top, so a funnel has a dark opening in it, whose edge is dashed as well where the funnel is lacking. The faces have D-138's colours also where something changed; only the outline is orange. A pin stands at 0.13 of the width and 0.84 of the depth as in D-147, but on a diamond at 0.32 and 0.72 and on a hexagon at 0.24 and 0.84, because D-147's place is outside their tops.

**Arrows** lie on the floor, from each step to the next one that the shown Commit has, from side to side. To the next row they lead from the front of one to the back of the other, and are fainter. The last leads to what comes out. What goes in has none.

**The lines of what is used** go from the top of the giver to the top of the user, with a head there. They go over what is between in a bow, which is bent straight up at both ends by 0.4 of the way between them. They are drawn for the part that is selected and the one under the pointer. They are white, or orange if only the shown Commit has them. A line leads to the part that holds its end, and is left out if that is one part. Several between the same two are one, in both Commits if they come from different ones.

**Names** have rows of at most 1.42 times the width of the part, and up to four. Rows end where a word does, which in code is also before a capital and behind a bracket. Below, paler and on one row, stands what a step's value is bound to, or the Type of what goes in. The letters are as large as they can be with no word of the name broken and nothing of that row cut. If no size does that, that row is cut first, and then a word is broken. Without room for both the name stands alone, then cut, then not at all. On the map it is cut to 200 characters. That of the selected part and of the one under the pointer has up to 1,000.

**If one Commit can't be taken apart,** the steps of the other have no sign of change, and words say so. With the missing Commit shown the floor is empty and says so.

**Limits.** Each is said in words where it cuts something off.
- *What goes in:* the first 500 have a place, and share the side of the floor among them. The list is one for both Commits, in the head's order with what only the base has in between, so before and after show the same ones at the same places. The words say how many there are, and whether one without a place came, went or changed. A line from an input without a place isn't among those on the floor, but the step that uses it has its pin.
- *Lines:* 500 at once, first those of the selected part.
- A part less than a point wide or deep isn't drawn until it is nearer.

Amends D-138, which has a pin on whatever changed. Amends D-137 and D-161, by which each input has a place. Amends D-147 for parts, and D-120 for the name of the selected part and of the one under the pointer.

*Why:* Nothing that changed may look unchanged (D-121), and it could if all that differs is where a step has its value from (FU-0145). The outline says that a step itself is another one, and the pin that you have to look further. The user has the sign because it is what now does something else. Lines drawn by themselves for this were tried on paper: a crafted Function would have 100,000 of them.

Nothing limits how many inputs a Function has, and 65,600 were measured (D-171). Each would be 0.0005 deep and could never be seen. 500 can: each is a point deep once a unit has 20 points. What else shares a floor has a limit already: one sheet comes out, a diamond has eight bands, and a Commit has at most 2,000 steps.

*Way back:* Numbers and one module each in the Core and the app. Nothing is stored.

**Amended by D-177** (2026-12-28): the signs and the lines are there on every floor in a Function, and not only on its own.

**Amended by D-184 and D-186** (2026-12-28): the inputs above the map, what is faint while a value is followed, and a second blue for calls that aren't known to be in the same File.

**Amended by D-196** (2026-12-29): an input without room for its name below its sheet has it on the sheet.

**Amended by D-203** (2026-12-29): the rows below a name, for calls and ends.
