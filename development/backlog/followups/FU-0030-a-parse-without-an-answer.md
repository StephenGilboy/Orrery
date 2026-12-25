---
id: FU-0030
picked_up_by: "SVC-0002"
status: "done: SVC-0002, D-88"
---

`Indexer::parse` always gives an answer. The Rust Indexer parses each File in a thread of its own, and if the system has no thread to give, it answers with no Functions and one error (IDX-0001, D-77). That is wrong, and in the cache it would stay until the tag's version is raised (D-45).

What would settle it: `parse` gives nothing when it has no answer. SVC-0002 then tells it as a problem and stores nothing, so the next open tries again. This changes the trait, so it needs `crates/core/src/model/indexer.rs` and `crates/index/src/functions/**` in that story's paths, and IDX-0003's Indexer changes with it. FU-0029 needs the same outcome for a parse that was called off, so the two are best done together.
