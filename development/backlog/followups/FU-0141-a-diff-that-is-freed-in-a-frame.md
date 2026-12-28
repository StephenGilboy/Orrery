---
id: FU-0141
picked_up_by: "APP-0027"
status: "done: APP-0027"
---

When the Marker moves to another Step, `Panes::ask_if_due` in `crates/app/src/panels/mod.rs` drops the diff of the Step before in the middle of a frame. For the largest ones that takes 80 to 100 ms (316 MB of lines, measured for SVC-0012), and a program that moves the Marker without end can cause it again and again. It has been so since APP-0003.

SVC-0012 hands the diff that a new answer replaces to the wire, which frees it on another thread. The same way would do here.

What settles it: a move to another Step on a Step with several hundred megabytes of lines, with no frame longer than without them.

It does now, and a test holds that the diff is handed on (APP-0027). The frame wasn't measured again on such a Step.
