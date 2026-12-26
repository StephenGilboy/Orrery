---
id: FU-0092
picked_up_by: ""
status: "open"
---

`given_the_dearest_text_when_it_is_parsed_without_the_log_then_it_stops_before_its_end` in `crates/index/src/functions/syntax.rs` holds the limit of 50,000 steps for the first parse of a File (D-115). It fails at 78,000, but not at 70,000 or 74,000, where `[;r#"x " y "#` takes 1,080 and 1,219 MB. The guard of D-77 alone lets it take 971 at most. The text of the test is so long that it takes its memory well before its parse ends.

What settles it: `repeat(2_000)` in place of `repeat(2_950)`. The second code review of SVC-0007 tried it: it passes at 50,000 steps and fails at 60,000. The limit itself is right, so this waits for the next story that changes the file, or for whoever changes the limit.
