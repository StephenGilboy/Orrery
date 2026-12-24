---
id: FU-0029
picked_up_by: "SVC-0003"
status: "open"
---

A File made for it can keep tree-sitter busy for hours, or take all the memory there is (IDX-0001, D-77). Two things are left:

- **Time.** `-}` over and over takes over 12 seconds at 5 KB, and hours at 2 MB, with little memory. The limit on steps doesn't see it, because each step is long. In SVC-0003 an open can be called off. That drops its result, but the parse would run on, and a thread can't be ended from outside. What would settle it: `Indexer::parse` is told whether it was called off and looks when the parser calls back, which it did at most 0.6 seconds apart. FU-0015 asks the same of `Repository::tree`. It needs `crates/core/src/model/indexer.rs` and `crates/index/src/functions/**` in the paths of the story that does it, and changes every Indexer.
- **Memory.** The limit stops the texts that were found, also with spaces, comments and strings between them. Some still get through, such as `[;` with a raw string that holds a quote after each. Then the app ends, each time such a Pull request is opened. What would hold for any File is a parser in a process of its own. Open question 10 asks whether a pinned analyser may run as one.
