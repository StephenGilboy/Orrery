---
id: FU-0185
picked_up_by: "APP-0024"
status: "open"
---

Since APP-0032 the window has the map of one Function and not that of the System (D-182, D-199). Two things in the code are there for the System alone, and nothing in the window uses them:

- `Panes::switch` in `crates/app/src/panels/mod.rs`, with which Space on the map folded a change in the diff (D-158). About 20 tests of the diff fold with it.
- In `Pressed` of `crates/app/src/zoom/mod.rs`, `gone_into`, `is_out` and `switched`, by which the map led the diff.

And one warning speaks of what the window no longer shows: when the file with your marks can't be used, it says that packages may stand elsewhere on the map than before (`StateUnusable` in `crates/app/src/shell/words.rs`).

The Tours show the System again. The story that brings that map into the window uses them, or takes them away with the tests that need them.
