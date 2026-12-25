---
id: FU-0041
picked_up_by: "SVC-0003"
status: "done: SVC-0003, D-92"
---

Two rules of SVC-0003 are in `core::walk` already (CORE-0004). `Walkthrough::has_steps` says whether opening again needs an Opened event, and `OpenedSteps` is made from `&Steps`. `Walkthrough::with` gives the state after one more event, so a command doesn't read every event back.
