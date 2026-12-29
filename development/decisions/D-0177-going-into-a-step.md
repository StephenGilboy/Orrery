### D-177 Going into a step [ENGINEERING 2026-12-28]

**Which steps open.** One with a floor (D-161), so a loop, a filter, a map or a reduce step with steps in it, and a decision with steps or with a way that changed. It opens as a File or a Function does: at the same sizes, along the same path, with its solid there until it is half open and then its floor. The floor has the colour of the step's own top, at 0.34 of its brightness, and an orange edge if the step itself changed. What stands beside a step that opens gets paler, and so do the arrows and the lines there, by 0.7 at the most, as beside a File.

**A click** on a step that opens goes in, and so does Return while it is selected, or a press by a reader's program. One without a floor is selected if it stands on the floor you are on. If it stands on another one, a click goes to that floor. Escape goes out one floor and selects the step that you came out of. Between two floors of one Function the diff and the Marker stay where they are.

**Signs on every floor.** The table of D-174 holds for each step with a place, on whichever floor it stands. A line of what is used is drawn on the innermost floor that both its ends are on, and leads there between what holds them. One from outside a step to something in it, or back, is so drawn on the floor around that step and not on the one in it. In there the pin and the words still say if what a step uses changed (FU-0164).

**Bands.** A decision's floor has those of D-161, with 0.6 units of the floor free around each and lighter ground, since two that touch look like one. On it stands at the left what it is for: the answer, `first` for what is done before it decides, or `3 more`. What else there is to say stands below that, behind it, or not at all if there is no room before the first step: `leaves`, `empty`, and in orange `leaves now`, `no longer leaves` and `something in them changed`. A band has an orange edge if its way came, went or changed in whether it leaves, or if something changed in the ways that the last one stands for. What changed on it has signs of its own. A reader hears each band before its steps, also one without any. It can't be pressed, since there is nothing to go into and no line to show.

**Lines to the last band.** One to or from a step in it isn't drawn, since that step has no place. The band says that something changed, and a step on another band that uses something else than before has its pin. That ends FU-0145.

**Where you are.** The row above the map goes on with the steps, `Polyphony › … › claims_for_routed › scopes = filter`, and a press on one goes there. A reader hears the same names. With nothing selected the line below the map has the words of the step you are in. If a name on two rows would have to be narrower than 48 points, the parts behind the System's give way to one button, `…`, until the others have room. It goes to the innermost of those that gave way, and is called `6 more, up to` and the name of that.

**`B`** moves nothing where the other Commit lacks the step: its floor is there, dashed. Where that Commit can't be taken apart, no step has a floor. Then you are in front of the Function at once, whose floor says why, and Escape leads to the File. You stay there when the first Commit is shown again. The same holds if another answer for the Function comes and the step isn't in it.

**What is kept.** The last two Functions (D-176), but the one that the map is still in isn't dropped while it leaves it.

**Deep floors.** Steps are up to 32 deep, and each floor is some 4 times smaller than the one around it. All is measured from the floor you are on, as in D-147. A ground that holds all of the pane is drawn as the pane alone. What else is far outside the pane is cut off or left out before it gets to the painter, so no number gets so large that it could lose digits. On a band steps can stand in two rows so close together that one in front reaches over the one behind it. So once the ground of a step holds all of the pane, nothing else on the floor around it is drawn. Until then, just after you went in, the one in front lies pale over up to a fifth of that floor, and a click there is for it.

**Read on the asking thread.** What the map draws of an answer is made of it once: every floor, and which lines stand on which. The thread that opened the Function does that too (D-176), and not the window's. For two versions with 2,000 steps and 100,000 lines each and nothing in common it takes some 60 ms in the container, and the window is left with 0.03.

**Names** of parts are there from 26 points of width on, and not from 40 as those of things: in a window of the usual size the steps of a Function with 32 of them are narrower than 40. One that changed has its name from 16 on, as before.

Amends D-137 for what is free around a band, D-147 for the width from which a part has a name, D-149 for the words of where you are, D-150 for the row above the map and for `B`, and D-174, whose signs were for the Function's own floor.

*Why:* One movement leads from the System to the last step only if a step is gone into as everything else is. Where you are has to be said by more than the picture, since the floors of two steps look alike. A line that comes from outside the floor could only begin at its edge, where it would say nothing about what gives the value. In front of a Function without steps the reason is on the floor before you, and three floors deep nothing would be.

*Way back:* Constants and one module each in the app, and one in the Core. Nothing is stored.

**Amended by D-184** (2026-12-28): what a click does while a value is followed, and the words of a band: which jump a way leaves by where it said `leaves`, and `no steps` where it said `empty`.

**Amended by D-190** (2026-12-29): `B`, while a value is followed, in a version that can't be taken apart.
