---
id: FU-0167
picked_up_by: "SVC-0017"
status: "done"
---

From the code review of the third part of CORE-0021. The code is right today; three small things are missing.

1. Seven of the 22 plain names in `PLAIN` (`crates/core/src/inside/plain.rs`) stand in no row: `i8`, `i16`, `i32`, `i128`, `isize`, `u16` and `u64`. If one were lost, a walk through a Function that takes it would begin with another value, and no test would fail.
2. `&'_ str` has no row either. It is plain because `_` belongs to a name.
3. The service hands on `CanEnd` but not `Followed` (`crates/service/src/api/inside/mod.rs`), which the window needs if it names the type.

What would settle it: a row for each in `a_type_is_plain_if_it_holds_one_text_one_number_or_yes_or_no` (`crates/core/tests/inside_change.rs`), and the name beside `CanEnd`.

Done in SVC-0017: the eight rows are there, and the service hands `Followed` on.
