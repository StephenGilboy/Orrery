---
id: FU-0116
picked_up_by: "IDX-0006"
status: "done: IDX-0006"
---

The Core describes `may_leave` of a step as whether it may leave the Function. For a step inside a closure D-131, 19 lets it mean leaving the closure, and the Indexer of IDX-0004 fills it in that way. Both plan reviews of IDX-0004 found it.

It waits because `crates/core/src/inside/` isn't in that story's paths, and nothing reads `may_leave` yet.

What settles it: the comment in the Core says what D-131 says, with the next story that changes `core::inside`.
