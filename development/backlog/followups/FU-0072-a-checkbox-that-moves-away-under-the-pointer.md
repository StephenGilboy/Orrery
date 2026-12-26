---
id: FU-0072
picked_up_by: "APP-0005"
status: "done"
---

The line that you went to with `Next change` or `Previous change` is remembered until you scroll (D-102). If that change alone fits in the pane, nothing scrolls and the checkboxes are in view. Click the checkbox of another change then, and the diff goes to the remembered line: the checkbox moves out of view under the pointer, with the focus on it. The first review of the third pull request of APP-0006 found it. It follows the decision, and nothing is lost.

What would settle it: try it in the real window of APP-0005. If it is in the way, a press on a checkbox in view keeps what is at the top of the pane and not the remembered line, in a decision that says so.

Tried in the real program: after `Next change` a click on the checkbox of another change took it 126 up from under the pointer. That is in the way, so D-108 changes it: the diff stays where it is.
