### D-158 The new map in the window [ENGINEERING 2026-12-27]

**What leads the diff.** Going into a File or a Function of the current Step brings its lines to the top, as selecting did on Strata (D-111). Whatever is folded there opens, as D-152 says, if you go in: to a thing of the floor you are on, or one further in, by a click, Return, or a press of a screen reader. Going out is going to the System, to the thing you are in, or to one around it, whether with Escape, `0`, a button of the way there or a click on a floor around yours. It brings the lines of what you come out into and opens nothing. Selecting with the arrows, a drag and zooming lead nowhere. Going into anything else leaves the diff and the Marker.

**The mark** at the left of a row in the diff, and the name above the diff (D-118), are for what the diff was last led to: what you last went into, or the change that `Next change` went to. Only a File of the Step and a Function that it changed have them. They go when you go to anything else, a group and a Function that didn't change among them, and when the Marker moves, unless `Go to step N` moved it: then the lines and the mark are those of the thing you go to. A click during a move counts from where the press stopped the map, and a key or a button of the way from where it was going. The words of the row end with `, shown on the map`.

**From the diff to the map.** `Next change` and `Previous change` move the map into the Function of the change, or into its File for lines outside any function. The focus stays in the diff.

**The line under the map** names the selected thing, or else the one you are in, or during a move the one it goes to. It has the words of D-149, and for a group or a File what isn't drawn in it.

**`Go to step N`** stands beside the line if that thing is a File or a Function changed in another Step. It does what Return did on Strata (D-117): the Marker moves, and then the lines come to the top. The map stays where it is and gets the focus. It gets it too if the button has it and goes because the Marker came there otherwise. Return that is still down then goes into nothing.

**When the Marker moves**, the map changes its pins and nothing else. What you selected stays, and nothing is selected for you, then or when a Pull request is opened.

**Space** folds the Function that the line names, and opens it again, if it is a change of the current Step.

**A thing is folded**, and its pin grey, if the Step changed something in it and all of that is folded. A File of the Step without a change can't be folded, so what holds one isn't grey. Changed lines outside every function are a change of their File. The Core works that out from the World, the changes of the Step and the choice that the window has. It is no query: the service doesn't know the choice.

**The Scene goes with Strata.** The slots of the Packages that are in a state file stay there, and no new ones are given.

Takes the place of D-54, D-70, D-85, D-86 and D-116, and of what D-111, D-112, D-117, D-118 and D-152 say of Blocks and Plates.

*Why:* After a click nothing is selected, so what speaks of “the selected thing” has to mean the one you are in as well, or the line and Space would do nothing most of the time. Going out isn't reading: a File that you folded would open each time you leave one of its Functions. The mark stays with the lines and not with the camera, since a drag moves the one and not the other. The map stays when the Marker moves because the place on it is yours; Claude moves it with a View (D-139).

*Way back:* What leads where is in `app::shell::window`, the mark in `app::panels`, the line in `app::zoom::below`. Strata and the Scene come back from history before the pull request that takes them out.

**Amended by D-181 and D-182** (2026-12-28): a list takes the place of the map of the System in the review window, and the map there is the one of a single Function. What leads the diff, the mark and `Go to step N` hold for the rows of the list.

**Amended by D-199** (2026-12-29): the map of one Function, which is the one in the window, doesn't lead the diff and doesn't follow it.
