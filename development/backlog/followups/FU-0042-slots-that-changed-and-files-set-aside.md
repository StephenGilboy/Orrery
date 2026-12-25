---
id: FU-0042
picked_up_by: "SVC-0001"
status: "done: SVC-0001, D-89"
---

Three answers of `store::state` that opening a Pull request has to handle (D-84).

- `keep_slots` gives `SlotsChanged` and stores nothing if another Orrery gave a slot since the table was read. Read the table and lay out again.
- Every `open` names the files that are set aside in the folder, whenever that happened, so that no crash can hide one. SVC-0001 says when the warning is shown, and that it goes once you move the file away. Two names can be one file, if a crash came in the middle.
- If another Orrery sets the file aside while this one has it open, every call is `Unavailable` from then on. Opening it again gives the new file and the warning.
