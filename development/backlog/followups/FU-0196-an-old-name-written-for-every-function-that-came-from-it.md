---
id: FU-0196
picked_up_by: ""
status: "open"
---

The row under a new Function in the diff has the name of the one that it came from (D-183), whole and on as many rows as it takes. All names of a File together have at most 10,000,000 bytes, but an old name is written once for each Function that came from it. The review of the third part of SVC-0015 made the rows of 80,000 new Functions that all came from one with a name of 990 letters: 0.47 s and 1,200,002 rows, against 0.01 s with short names. They are made again when the pane gets another width, so dragging its edge would be slow.

It waits because no real pull request like it is known, and the lines of such a File are left out as before.

What would settle it: cut the old name in that row once the letters of the Step are used up. `crates/app/src/panels/rows.rs`, `Rows::new`, counts them. The next story that changes the rows of the diff can take it.
