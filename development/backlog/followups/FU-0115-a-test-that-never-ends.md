---
id: FU-0115
picked_up_by: "STO-0004"
status: "done: STO-0004"
---

`given_four_that_give_slots_at_once_then_each_has_to_read_again_at_most_and_none_is_lost` in `crates/store/tests/state.rs` tries again for as long as the answer is `SlotsChanged`. If a fault in the code sets the state file aside at every opening, or never lets a table fit, the test goes on for ever and the gate hangs without a word. Two runs that broke the code on purpose for STO-0003 (#171) found it. It says nothing wrong about the code as it is.

What settles it: a limit on the number of tries, above what four writers can need, after which the test fails and says so.

STO-0004 settled it. The limit is 46 tries for one slot, since the other three writers store 45. The four now open the file before their threads start, because a thread that failed before the barrier left the others waiting there. Under both faults the test fails in well under a second.
