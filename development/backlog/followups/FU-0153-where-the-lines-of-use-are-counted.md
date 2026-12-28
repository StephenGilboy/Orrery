---
id: FU-0153
picked_up_by: "IDX-0006"
status: "done: IDX-0006"
---

What an opened Function weighs counts the lines of what is used in its list (D-171). On the floor there can be fewer, since several to the ways that one band stands for become one (D-161). The code review of #229 counted those on the floor instead, and no test failed. No Indexer gives such lines yet, so nothing real depends on it before IDX-0006.

It also found that the comment on `OF_A_STEP` in `crates/service/src/api/inside/kept.rs` says that the most found for a step was about 2,000. That is the estimate. Measured beside the bytes it was about 1,800.

What settles it: the unit test of a size in `crates/service/src/api/inside/mod.rs` has a Function with more lines in its list than on its floor, and the comment has the right number. IDX-0006 has that folder in its `paths:` for this.
