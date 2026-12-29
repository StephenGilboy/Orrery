### D-150 How you go in and out on the new map [ENGINEERING 2026-12-27]

**What moves and what jumps.** A click, Return, Escape, `0`, a button of the way there and a press by a reader's program follow the path of D-138. A drag, two fingers, the wheel, a pinch, `+`, `−` and what an arrow brings into the pane are there at once. `B` moves nothing.

**The path.** That of van Wijk and Nuij with ρ = 1.3, in 0.42 seconds for each unit of its length, at least 0.35 and at most 2.2, slow at both ends (*t*²(3 − 2*t*)). Its width at a point is that of what would fill the pane there, so it doesn't depend on the pane. If macOS says to reduce motion, a move is over in the next frame.

**What ends a move** where it is: a press of the pointer on the map; the wheel, two fingers or a pinch there that go some way; and a key of the map while it has the focus. Then they do what they always do. Three things don't:
- *Escape* goes out from where the map was going, and not from where it is.
- *A double click* goes in once. A press of the first button at most 0.3 seconds after the last click and at most 6 points from it ends nothing and clicks nothing, unless it is dragged.
- *What macOS sends after two fingers are lifted* is thrown away once a move has begun, until fingers or a wheel come again.

**What a click means:**

| Clicked | What happens |
| --- | --- |
| A thing's solid while it is less than half open, its pin or its name | Goes in |
| The floor of a thing that you aren't on, or the System's | Goes to that |
| The floor you are on, or nothing | Nothing is selected any more |

The name of an area and the line on an empty floor count as the floor. What is drawn last at a point is what you see and click. A dashed thing has its top alone.

**The selection.** Going in takes it away. Escape selects what you came from, `0` leaves it, and so does Escape on the System's floor, which shows all of the System. The selected thing has a white line around it, 2 points wide and 3 points off: around its solid, around its top alone if it is dashed, and around its floor once it is open.

**Arrows** go by the middles of things on the floor, not on screen: of those that way within 45 degrees the one with the least way along plus twice across, and if there is none, the same of all that way. With nothing selected, the thing nearest to the middle of the pane. If the solid isn't whole in the pane less 8 points around, the map goes straight towards it as far as it takes, and all the way if it is larger than that or more than half open.

**The wheel.** The first button drags. Two fingers move and a wheel zooms: egui says which it is, and a Magic Mouse counts as two fingers. Where nobody can say, it zooms. A line is 50 points, and 200 points are a factor of e. `+` and `−` are a factor of 1.25 around the selected thing if its middle is in the pane, and else around the middle of the pane.

**Limits.** The System gets no smaller than 0.7 of its size when all of it fills the pane. You get no nearer than where the narrowest thing on the floor you are on fills the pane, or 4 times the size of a thing on whose floor nothing stands. Some of the System's floor stays in the pane without a margin of 40 points on each side, or of a quarter of that side if that is less. Only where that pushes the map back does what is under the pointer move.

**The thing under the pointer** has its name before others have theirs, but for the selected one, and once the pointer rests there the whole name shows. Nothing is under it during a move or a drag.

**The row above the map** has a button for each part of the way there, `not in this version` where that is so, and `Before` and `After`. Names are cut first, the longest first. Where they would get narrower than 48 points, the rest goes to a second row.

**For a reader** the text that says where you are is said when it changes, and during a move it is that of the end. An item can be pressed, which goes in. Of `Before` and `After` the shown one is told as pressed.

`objc2-app-kit` is a new dependency of ours, on macOS alone, for the one question whether to reduce motion. `eframe` and `rfd` bring it already.

Adds to D-138, D-147 and D-149, and changes D-138 for Escape during a move.

*Why:* The path and its times are those of the trial that Stephen liked. A move takes a third of a second or more, so a second Escape would almost always come during the first, go out of the same thing again and be lost, and the press of a double click would leave you between two places. All things of today's map open, so a click goes in, and the keys select.

*Way back:* Constants and one module each in `app::zoom`. Nothing is stored.

**Amended by D-177** (2026-12-28): the row above the map leaves out parts of a long way, and `B` leads out of a step to the Function if the other Commit has no steps to show.

**Amended by D-182 and D-183** (2026-12-28): the row above the map, `0`, Escape and zooming out on the map of one Function, and the old name of a moved Function in place of `not in this version`.

**Amended by D-199** (2026-12-29): the map of one Function has limits of its own.
