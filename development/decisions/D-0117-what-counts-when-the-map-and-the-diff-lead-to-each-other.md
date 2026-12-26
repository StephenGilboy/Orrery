### D-117 What counts when the map and the diff lead to each other [ENGINEERING 2026-12-26]

What D-111 leaves open. Each is the plainest choice, for you to change once you have used it.

**An arrow** with no Block that way selects nothing, so the diff stays where it is.

**While the diff is being read**, the last selected File or Function of the current Step counts. A Package or a Block of another Step doesn't change where the diff is going. The wheel, a key or the scroll bar calls it off if it moves the lines, and so does a press on a checkbox or `Show all`. `Next change` and `Previous change` go to their own place instead. `Whole file`, `Try again`, Tab and Space on the map don't call it off, also where `Next change` was going. If that change is hidden by then, the diff goes to the path of its File.

**After Return on a Block of another Step**, and before the Marker moves, only another File or Function of that Step takes its place. If something else is selected when the Marker arrives, the last of these is selected again. A second Return that is dropped, because the first is still waiting, changes nothing.

**The first File** of a Step, to which the selection goes otherwise, is the first in the diff.

**What the Narrator does** counts as far as the window has shown it. If the Marker goes to a third Step and on to yours before the next frame, your lines come to the top.

**The bar** at the left of a row has the colour of a done segment, as in the list of the Commits. It is drawn over the line around what has the focus.

Adds to D-108 and D-111. Changes D-54, where the first File is the first on the map, and what the code did after D-102, where Space on the map called off where `Next change` was going.

*Why:* A diff takes a moment to read and a command up to five seconds. With these rules it makes no difference how long: the same presses end at the same lines. The selection and the top of the diff always belong together, because the one tells you what the other is.

*Way back:* `Panes::select`, `Panes::go_to` and the target of the diff pane, in `app::panels`. Nothing is stored.
