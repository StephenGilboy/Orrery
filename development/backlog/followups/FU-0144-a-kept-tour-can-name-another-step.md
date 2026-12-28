---
id: FU-0144
picked_up_by: "SVC-0011"
status: "open"
---

The id of a step inside a Function is its place in the list of steps matched from two Commits (D-161). It is the same whenever one build of Orrery opens the same two Commits. A later build with another rule for what a step is (D-119) or for how two are matched (D-121) can count otherwise, and a Tour that was kept then names another step without a word.

What settles it: SVC-0011 says what becomes of a kept Tour that names steps after such a change. It could keep the name of the step beside its id, or a version of the rules, and show the View without what no longer fits.
