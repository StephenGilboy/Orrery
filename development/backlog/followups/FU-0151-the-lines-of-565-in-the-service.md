---
id: FU-0151
picked_up_by: "IDX-0006"
status: "open"
---

The service's test of `claims_for_routed` before and after #565 compares what `Service::inside` gives with the tree that the Core's tests have written by hand. The written one has the lines of what is used, and no Indexer gives them before IDX-0006. So the test leaves them out of both.

What settles it: IDX-0006 takes that exception out of `crates/service/tests/inside.rs`, so that the whole tree is compared, and has that file in its `paths:`.
