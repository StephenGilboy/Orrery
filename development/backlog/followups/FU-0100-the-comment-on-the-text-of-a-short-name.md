---
id: FU-0100
picked_up_by: "CORE-0014"
status: "done: CORE-0014"
---

The code review of CORE-0013 found that `ShortName::as_str` in `crates/core/src/model/application.rs` is described as “The text it was made from”. The comment comes from the macro `text_of!`, which was written for ids. It is wrong for a short name: `fugue-core` gives `fugue`.

It waits because nothing reads that text yet but the tests.

What settles it: a method of its own on `ShortName`, or a comment in the macro that holds for both, when the Scene of the zoom first reads the text.
