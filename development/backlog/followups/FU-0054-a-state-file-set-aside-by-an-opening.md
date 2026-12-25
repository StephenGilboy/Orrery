---
id: FU-0054
picked_up_by: "SVC-0003"
status: "done: SVC-0003, D-92"
---

Opening a Pull request opens the state file on a handle of its own (D-89). If the file is damaged by then, that opening sets it aside, and a `State` that the service still holds is `Unavailable` from then on. So SVC-0003 has to open its own again after each opening.

An answer with the warning `StateUnusable` is complete, but there may be no state file at all. SVC-0003 says what a command does then.
