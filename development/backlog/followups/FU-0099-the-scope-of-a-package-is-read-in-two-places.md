---
id: FU-0099
picked_up_by: "APP-0021"
status: "done: APP-0021"
---

Where the scope of an npm Package ends is written twice in the Core: in `scope_and_name` in `crates/core/src/map/label.rs`, which keeps the scope, and in `without_scope` in `crates/core/src/model/application.rs`, which doesn't need it. Both follow D-76.

It waits because `map/label.rs` and `model/package.rs` are not in CORE-0013's paths, and the labels of slice 1a go when Zoom 1 replaces the Strata.

If both are still there when the Scene of the zoom is built, make it one function of `Package`.

`map/label.rs` went with Strata, so only `without_scope` is left.
