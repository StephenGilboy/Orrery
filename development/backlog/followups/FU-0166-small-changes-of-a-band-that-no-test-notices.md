---
id: FU-0166
picked_up_by: "APP-0035"
status: "done"
---

The review of the last part of APP-0023 broke the code of a decision's bands in 51 ways, and no test noticed five of them. The code is right in all five: a way that the shown version lacks says whether it leaves in the other one, a band's words get paler beside a step that opens, they stand in the part of a cut band that you see, and they take no room while they can't be seen. The fifth is code that never runs: the words for one more way, since the last band stands for two at least.

It waits because nothing on the screen is wrong, and the review of that pull request was through.

CORE-0021 has the test for a way that the shown version lacks.

What settles it: a test for each of the other three, and `more way` gone from `crates/app/src/zoom/words.rs`. The next story that changes the inside of a Function on the map can take it.

**Settled by APP-0035** (Dec 30, 2026): each of the three has a test, and `more way` is gone. That words which can't be seen take no room can be seen in one kind of view only: a decision that has nothing to do with the followed value begins to open on a band, and a long name behind it stands over it. Without the condition that name loses a row.
