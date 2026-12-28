### D-147 How the new map is painted, and where D-138 leaves room [ENGINEERING 2026-12-27]

**egui's shapes, from the back to the front.** The zoom goes through its floors from the back to the front and gives egui filled shapes and lines. D-71 gave Strata a wgpu pipeline of its own, with depth.

This departs from the letter of D-28, which is Stephen's: “egui for the panels and wgpu for the map”. The shapes reach the screen through wgpu, but by way of egui's renderer and not a pipeline of ours. The Orchestrator lets the build go on because it can be undone in one file. It was put to Stephen as a choice he can turn down, and he agreed to it on Dec 27, 2026.

- *Won:* a thing that opens can fade, which needs this order anyway. No shader, no textures as large as the pane, and lines, folds, ticks and pins that we don't cut into triangles.
- *Lost:* nothing keeps two solids apart where they would stand in each other, so the order has to be right; a test compares it with rays. The work of a frame is on the processor.
- *The limit:* a frame with all of Fermata's 78 Files on screen takes at most 8 ms on the Mac mini. If it takes more, the pipeline comes back and not a higher limit.

**How large a thing is.** In a pane *W* by *H*, a unit of a floor that fills it has *f* points, the smaller of 0.94 *W* / 112 and (*H* − 40) / 48. A thing has size 1 when it is 100 *f* wide; that is “the size it has when you are in it”. The middle of the pane is the camera's point.

**While a thing opens,** *o* goes from 0 at a size of 0.34 to 1 at 0.74, slowly at both ends (*t*²(3 − 2*t*)).

| | How much of it is there |
| --- | --- |
| Its solid, with sign and outline | 1 − *o* |
| Its floor | 3*o*, at most 1 |
| What stands on its floor | 1.7*o* − 0.3, between 0 and 1 |
| The other things beside it | 1 − 0.7*o* of the one that is most open and in the pane |
| Its own name, and the pin on its top | 1 − 2*o* |
| The names inside, and the pin at its floor | from *o* = 0.5 on, 2*o* − 1 |

The selected thing's name is the exception: it is there as long as the thing is drawn. An open floor keeps the orange outline.

**What the shown Commit lacks** is a dashed outline in the thing's own colour, orange if its code changed, without sides or a fill, and with its sign. It opens to a dashed floor.

**A pin** stands on its thing's own top, at 0.13 of its width and 0.84 of its depth, so that it doesn't hide the name of what is behind. Its head has a radius of 0.105 of the thing's width on screen, at most 12 points and at least 5, but never more than a fifth of the width. Its middle stands 0.47 of the top's height on screen above its foot. From a radius of 7 on it has the number, and grows by 0.7 of its radius for each digit after the first. The pin of an open floor stands at its front left corner, with a radius of 9 and its middle 2.15 of that above the corner; the System, which is always open, has its there. In a large application a sheet is about 30 wide, and a head of 3 couldn't be told from a speck.

**A sign** lies in the middle of its top, in a square as on the page of the diff: 1.3 times as deep as the top for a File, and 1.1 times for a Function, whose *f* fills more of it. A top narrower than 16 has none.

**Names.** First the selected thing's, then that of the one under the pointer (APP-0020), then those with a pin, then the others from the back to the front, and last those of the areas. Each is tried whole at 13, 12, 11 and 10 high, on as few rows as it needs, then at 10 with its end cut off, and then it is left out. A row has at most 1.25 times the width of the thing, and at least 72 points; a File has one row of 1.13 times its width. A name keeps off other names, off solids and pins that aren't its own, and is whole in the pane. A thing narrower than 40 has none, unless the Pull request changed it: then it has one from 16 on, whole or not at all. A changed File's row is at least 120 wide while its whole name has room there. The name of an area stands in its front right corner, where the last row of sheets most often leaves room and no pin is.

A File is called by its file name, with as many folders before it as tell it from the other drawn Files of its Package, and a Function by the last part of its name. The selected thing has its full name, that of a File with its folders, at 13 on up to six rows as wide as the pane less 24. After that it ends with `…`. It has a ground of its own, stands as near its place as the pane lets it, and may cover things but no name.

**Odd characters** stand as their number, as in D-95, underlined and in the colour of the name. Only the first 1,000 characters of a name are looked at.

Amends D-71 for the zoom, and D-138, where the selected thing's name had no limit. Adds to D-95, D-137 and D-138.

*Why:* In front of an application with 60 Files each sheet is about 30 wide, and by one limit for all there would be 60 sheets and no name, just after Stephen said of the old map that everything looks the same. So what changed, and the Packages, have theirs there too, where there is room between the rows of sheets. The angle is fixed and things on a floor stand beside each other, which Strata's Plates don't. The numbers of the opening and the size are those of the trial that Stephen liked. A pin above a thing hid the name behind it in the sketch of Dec 27, 2026.

*Way back:* What is drawn is a list of our own, in points and in order, and `zoom/paint.rs` alone gives it to egui. A wgpu pipeline replaces that file. The rest are constants. Nothing is stored.

**Amended by D-174** (2026-12-28): where a pin stands on a diamond and a hexagon, how wide a name's rows are inside a Function, and a dashed opening for a funnel.

**Amended by D-177** (2026-12-28): a part of a Function has a name from 26 points of width on.
