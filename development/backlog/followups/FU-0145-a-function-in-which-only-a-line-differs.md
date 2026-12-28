---
id: FU-0145
picked_up_by: "APP-0023"
status: "done: APP-0023 (D-177)"
---

It can be that only a line of what is used differs, as when `let r = a;` before `f(r)` becomes `let r = b;`. Then no step is marked, and `something_else` is false, because the line shows it. But APP-0013 draws lines only for the step that is selected or under the pointer, so until then the Function looks unchanged.

A line between two steps that are both in ways without a band of their own shows even less. If way 9 of nine starts to use the step in way 8, the last band says that something in there changed (D-161), but no line is given, and the closed diamond says nothing. So it is seen only by going into the diamond, and selecting a step doesn't help.

What settles it: one of the two stories shows such lines, or says it in words, as APP-0023 does for `something_else`. The same goes for a band that says that something in it changed without showing what.

APP-0013 settled it for a Function's own floor (D-174): a step has a pin if it uses something else, or if anything in it does, also in a way without a band of its own. The words say `what it uses changed` or `something in it changed`. What is left is for APP-0023: the floors in a step, where a band can say that something in it changed without showing what.

APP-0023 settled the rest (D-177): the signs hold on every floor, and the last band says `something in them changed`, with an orange edge.
