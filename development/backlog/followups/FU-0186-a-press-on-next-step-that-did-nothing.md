---
id: FU-0186
picked_up_by: "APP-0032"
status: "open"
---

`you_open_it_walk_its_steps_mark_each_and_find_all_of_it_again_after_a_restart` in `crates/app/tests/walkthrough.rs` failed once in CI's `check`, on Dec 29, 2026, on #268 at 3166fe60 (run 52485289904). The other 23 tests of that file passed. #268 changes nothing that the window uses.

The window said "Step 2 of 3" and "Understood 2 of 3" when the 60 seconds were over. So the mark of step 2 was there, the test had pressed "Next step", and the window never went to step 3. No wake in that minute brought step 3, and the log doesn't say whether there was one. The press was lost, or the answer to it was.

It waits because it was seen once, and because the window belongs to another story. That test came through on every earlier run of #268. The list of what was touched came into the window with #266, shortly before.

What settles it: run this test many times over with the other tests beside it, on a busy machine. If the press is lost in the test alone, the test has to press again or wait for the button. If a person's press can be lost too, the window is to be repaired.
