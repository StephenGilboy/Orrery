---
id: FU-0130
picked_up_by: ""
status: "open"
---

`a_long_message_is_read_at_once` in `crates/app/src/panels/marks/tests.rs` reads ten texts of a million bytes and fails if that takes 20 seconds. On Dec 27, 2026, it failed on GitHub for #195, which touches nothing near it: the group it is in took 95 seconds there, and 16 in the runs before and after. On an idle machine the group takes 9. So the check can be red with no fault in the code, and somebody has to find that out each time. `a_long_text_of_nothing_but_marks_is_read_at_once` and any other test with a limit in seconds may do the same.

It waits because it belongs to no story in work, and the next run passed.

What settles it: say what the limit is for, which is that the time grows with the length and not with its square, without a number of seconds. Either count the steps that reading takes, or read a text and one of four times its length on the same machine, take the shortest of several runs of each, and ask that the longer takes less than, say, eight times as long: with a square it would be sixteen. Then look for the other tests that compare a time with a number.
