---
id: FU-0040
picked_up_by: "STO-0002"
status: "done"
---

What CORE-0004 settled for the store (D-82).

- An event says what it replaces by its subject. The subject's text is a column from version 1 of the schema on, and adding an event removes the rows of its Pull request that have the same one. An Opened has none, and replaces nothing.
- The order of the events is the order they were added in, not that of their times.
- An error from reading an event's JSON can quote what it read, and that can be Narration. Its text doesn't go into a log line.
- The fold takes any list, but a row whose JSON the Core refuses is no event. The plan says what happens to it.
