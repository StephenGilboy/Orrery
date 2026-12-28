---
id: FU-0145
picked_up_by: "APP-0013, APP-0023"
status: "open"
---

It can be that only a line of what is used differs, as when `let r = a;` before `f(r)` becomes `let r = b;`. Then no step is marked, and `something_else` is false, because the line shows it. But APP-0013 draws lines only for the step that is selected or under the pointer, so until then the Function looks unchanged.

What settles it: one of the two stories shows such lines, or says it in words, as APP-0023 does for `something_else`.
