---
id: FU-0029
picked_up_by: "SVC-0003"
status: "open"
---

A File made for it can keep tree-sitter busy for hours, or take all the memory there is (IDX-0001, D-77). The same holds for a TypeScript File (IDX-0003, D-83). Three things are left:

- **Time.** In both languages `-}` over and over takes over 12 seconds at 5 KB, and hours at 2 MB, with little memory. The limit on what errors cost doesn't see it, because each error takes long. In SVC-0003 an open can be called off. That drops its result, but the parse would run on, and a thread can't be ended from outside. What would settle it: `Indexer::parse` is told whether it was called off and looks when the parser calls back, which it did at most 0.6 seconds apart. FU-0015 asks the same of `Repository::tree`. It needs `crates/core/src/model/indexer.rs` and `crates/index/src/functions/**` in the paths of the story that does it, and changes every Indexer.
- **Memory.** Two limits stop the texts that were found (D-77, D-83). What gets by them takes 1,037 MB at most in Rust and 1,543 MB in TypeScript, as far as we have seen. Twice a worse text was found after we thought that we had the worst, so there may be more. If something does, and the machine doesn't have it, the app ends, each time such a Pull request is opened. What would hold for any File is a parser in a process of its own. Open question 10 asks whether a pinned analyser may run as one.
- **A File that was given up looks like one with a single error.** It has no Functions and one error, so you can't tell. It happens to a long File in which the parser finds many errors: a broken one, or one that `rustc` accepts with much syntax that the grammar doesn't know, such as `Q<-1>` or `pub safe fn` (D-77 has the sizes), or in TypeScript `interface A<out B>` (D-83). What settles it: the Indexer reports “given up” as an outcome of its own, beside the one that FU-0030 asks for, and the window then says that this File's Functions couldn't be read. It needs `crates/core/src/model/**` and the paths of a story of the window too.
