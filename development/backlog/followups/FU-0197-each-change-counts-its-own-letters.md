---
id: FU-0197
picked_up_by: ""
status: "open"
---

`Rows::new` in `crates/app/src/panels/rows.rs` counts the letters of each change of a File for the limit of D-95: its name and what is said of it. No test notices if those of the first change are counted for every one. The third review of the last part of SVC-0015 found that; the code counts rightly.

It waits because only a test is missing.

What would settle it: `only_the_function_that_came_from_another_one_says_so` in `crates/app/src/panels/rows/tests.rs` also calls `told_of` with exactly the letters that its File takes, and with one fewer. Its line is there with the first number and gone with the second. The reviewer tried that. The next story that changes the rows of the diff can take it.
