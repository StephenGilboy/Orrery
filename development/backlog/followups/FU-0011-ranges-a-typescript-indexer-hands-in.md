---
id: FU-0011
picked_up_by: "IDX-0003"
status: "done: IDX-0003, D-83"
---

The Core now settles which lines a doc comment keeps, and counts refused Functions as errors (CORE-0001, D-66). For IDX-0003: a `/** */` block that shares a line with its function loses that line to the code, and is gone if it has no other. Hand in the ranges as they are, and test `/** doc */ export function f() {` on one line, which has a signature and no doc. A decorator above the block is like an attribute in Rust (FU-0010): the Core keeps the signature from below the doc. A one-line method under a decorator and a doc is a body and no signature, or it is refused. Build the result with `ParsedFile::read` and pass on the refused `ParsedFunction`s, too.
