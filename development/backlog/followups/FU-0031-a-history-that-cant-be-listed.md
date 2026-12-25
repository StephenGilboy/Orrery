---
id: FU-0031
picked_up_by: "APP-0004"
status: "done"
---

GIT-0002 gives three answers that APP-0004 has no words for yet (D-78):

- `CannotReadHead`: the history can't be listed, but a Commit can still be opened by its id. The list needs the reason in its place, with the field for an id beside it.
- `TooManyBytes` for a search: the number isn't among the newest Commits that were read, and may be on an older one.
- `TooManyBytes` for one Commit whose message is over 2 MB: it is in the list and can't be opened.

A title can hold control characters and marks that turn text around. The window has to show it as one line of plain text all the same.
