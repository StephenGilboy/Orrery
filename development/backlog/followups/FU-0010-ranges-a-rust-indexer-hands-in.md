---
id: FU-0010
picked_up_by: "IDX-0001"
status: "done in IDX-0001"
---

The Core now settles which lines a doc comment keeps, and counts refused Functions as errors (CORE-0001, D-66). That changes four things for IDX-0001:

- "The signature runs from the first attribute" describes what is handed in. When the attribute stands above the doc comment, the Core keeps the signature from below the doc.
- A doc's last line is the line of its last character. In tree-sitter-rust 0.24.2 a `///` node includes its newline, so its end is column 0 of the next line. Handed in as it is, a doc under an attribute can turn into code without a word. Test `#[inline]`, `/// doc`, `fn f() {` in three lines, and expect the doc on line 2.
- A one-line function under an attribute and a doc comment is a body and no signature. If the attribute's line is handed in as a signature, the Function is refused and counted as an error.
- An attribute can stand in the middle of a doc comment, as in `cc` 1.15.0. Hand in only the last unbroken run of `///` lines. Handed in as one doc with the attribute in it, the lines below the attribute turn into code.

Build the result with `ParsedFile::read` and pass on the refused `ParsedFunction`s, too.
