---
id: FU-0050
picked_up_by: "APP-0007"
status: "done: APP-0007"
---

The white line around the selected Block gets thinner with its top (`box_colour` in `crates/app/src/strata/map.wgsl`), so that something of the fill is left. On a top 2 pixels deep, which only a very large map has, it is a quarter of a pixel and hardly shows. APP-0007 can go nearer to such a Block, and says how the selected one is found in a map that is all in the pane.

Two smaller things from the same review: no test tells the 10-point letters below the map from 12 or 8, and in a window 60 points wide or less the state there is partly cut off, where the design page says “always”.
