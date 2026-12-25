### D-86 How the map turns and zooms [ENGINEERING 2026-12-25]

**Turning.** Shift and an arrow turns the map by 5 degrees, and a drag with the main button by a quarter of a degree a point. The near side of the map goes the way of the arrow or the pointer: to the right it goes right, down it comes down, so you look from steeper. The camera turns at most 45 degrees to either side and looks down at 20 to 80 degrees.

**Zooming.** `+` or `=` makes the map a quarter larger and `−` as much smaller, around the selected Block, or the middle of the pane if none is selected. The wheel, two fingers and a pinch zoom around the pointer. All the way out is the whole map. From nearest, the largest Block takes up half the width or half the height of the pane. The eye doesn't move: the same view gets larger. With Ctrl or Cmd, `+`, `−` and `0` stay egui's, for the size of the whole window.

**`0`** goes back to the first view (D-85). Shift doesn't count for `0`, `+` and `−`, since some keyboards need it. A move is complete in the next frame. Another Step leaves the view as it is.

**What stays in place.** On each way on which the upright rectangle around the map is larger than the pane it covers the pane, and else it is in the middle. Parts of the pane can be bare all the same when the map is turned. The selected Block is always in the pane. Turning keeps it where it is on screen, as far as that allows.

**Names** run along the row of their Block and fit its slanted top. Up to 5 degrees to a side they stay level. When the map is enlarged they can have 14, 18 or 22 points.

**What covers what.** D-70 spaces the sheets for the first camera. Turned or from steeper, a sheet can cover Blocks and whole rows of a lower Plate. A click selects what is seen. A name stands only where nothing is in front of it, and so do the name of a Plate and the number of the Step. The selected Block has its white line and its number drawn over whatever is in front.

**A double click** activates the Block that its first click selected. The second click selects nothing, since the first can have moved the map.

Adds to D-54 and D-85.

*Why:* D-54 took all the plain arrows for moving between Blocks. Moving the eye nearer instead would show more depth, but it can end up inside the map and gives the names of one row different sizes. Upright names have no room on a turned top: at 45 degrees hardly one of 51 fits. Other limits for steepness would keep the sheets apart, but then the map could not be looked at from another side.

*Way back:* Change the numbers in `strata/view.rs`. Nothing of it is stored.
