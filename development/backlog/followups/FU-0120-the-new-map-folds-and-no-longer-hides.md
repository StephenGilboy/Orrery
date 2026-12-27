---
id: FU-0120
picked_up_by: "APP-0021"
status: "done: APP-0021"
---

APP-0021 speaks of a change's checkbox in the diff and of hiding a change with Space, as D-73 had it. Since APP-0018 a change is folded (D-130, D-148): the diff has an arrow in place of the checkbox, a File can be folded too, and the map says `folded`. `Panes::folded()` gives the changes that count as folded, those in a folded File too, and a press of Space on a folded one opens its File as well. It works in a Step with one change, too.

What settles it: APP-0021 has the words and the behaviour of D-130 in its acceptance lines before it is planned, and the new map draws what `Panes::folded()` gives.
