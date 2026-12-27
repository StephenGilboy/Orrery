---
id: FU-0117
picked_up_by: "APP-0021"
status: "done: APP-0021"
---

APP-0021 takes the Scene away, and its `paths:` don't have `crates/service/src/lib.rs`, where `service::map` passes the types of the Scene on. The World's stand beside them there, in `service::world`. The plan review of SVC-0010 found it.

It waits because the Scene is what the window draws until then.

What settles it: APP-0021 adds the file to its paths and takes `service::map` out, or what is left of it that nothing uses.

What is left of `service::map` is `BlockId`, `FunctionEdit` and `Kind`, and all three are used.
