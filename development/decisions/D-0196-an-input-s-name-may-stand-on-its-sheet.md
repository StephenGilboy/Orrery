### D-196 An input's name may stand on its sheet [ENGINEERING 2026-12-29]

What goes into a Function lies on the map as sheets, close behind each other, with each name below its sheet (D-174). With several inputs there is often no room between two sheets, and the names in the middle were missing. Then the name now stands on the sheet itself, in dark letters, as large as fits on one row there and cut with `…` if it is too long for the smallest. Its Type isn't written there.

While a value is followed, the names of the faint steps are placed last, so they have the room that the others leave.

Only sheets have this. The top of a step is small, and its picture says what kind of step it is.

**The list ends following.** The button `What was touched` puts the list of what was touched in the place of the map (D-188), and that has no value to follow. So it ends following, and the diff is back beside the list. The map stays in the Function, and there you can begin again. Closing `About this pull request` ends it too, since that is the way back to the diff.

**A click on the stop you are at** goes into it if it has steps in it, also if it is the first click there: you are at it already, so there is nothing else it could mean. A step that only the arrows selected is no such stop. A first click goes to it, or selects it if it is faint.

It amends D-174, and D-190 in what ends following and what a second click is.

*Why:* The walk begins with what goes in. In `publishing` of #710 the button said `Follow slug`, and no sheet on the map was called `slug`. Smaller letters weren't enough, and more room between the sheets would make the floor of a Function with ten inputs mostly empty.

*Way back:* One function in `zoom/names.rs` and its field `top`, and one line in `shell/window.rs`.
