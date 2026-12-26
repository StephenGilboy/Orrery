---
id: FU-0077
picked_up_by: "APP-0005"
status: "done"
---

The service keeps the last run when another Repository opens (D-94), and `LastRun` has the ids of the Pull request but not the Repository. The diagnostics (APP-0008) show it under the name of the Repository that is open now. So after you open another one, its list leads to numbers and problems of a Pull request in the one before, and nothing says so.

What would settle it: `LastRun` has the folder of its Repository, and the diagnostics say which one it was when it isn't the open one, with a test. That is a small change in `crates/service/src/api/queries` and `crates/app/src/shell`.
