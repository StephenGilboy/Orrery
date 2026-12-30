---
id: FU-0166
picked_up_by: "APP-0035"
status: "done"
---

The review of the last part of APP-0023 broke the code of a decision's bands in 51 ways, and no test noticed five of them. The code is right in all five: a way that the shown version lacks says whether it leaves in the other one, a band's words get paler beside a step that opens, they stand in the part of a cut band that you see, and they take no room while they can't be seen. The fifth is code that never runs: the words for one more way, since the last band stands for two at least.

It waits because nothing on the screen is wrong, and the review of that pull request was through.

CORE-0021 has the test for a way that the shown version lacks.

What settles it: a test for each of the other three, and `more way` gone from `crates/app/src/zoom/words.rs`. The next story that changes the inside of a Function on the map can take it.

**Settled by APP-0035** (Dec 30, 2026): the words of a band beside a step that opens and those of a cut band have a test, and `more way` is gone. The third has none, because nothing can be seen of it: the review compared the texts of 920 views of a step on a band that opens, with and without the condition `there.names > 0.0` in `crates/app/src/zoom/scene/inside.rs`, and none differed. The condition only saves work.
