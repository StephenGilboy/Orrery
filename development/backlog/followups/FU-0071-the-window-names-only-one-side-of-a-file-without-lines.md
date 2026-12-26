---
id: FU-0071
picked_up_by: "APP-0008"
status: "done"
---

A File comes without lines if either side of the change is binary, over 2 MB, a symbolic link or a commit of another repository (D-44). The window's words, in `crates/app/src/panels/words.rs`, say only what the File is: “A symbolic link, so there are no lines to show.” If a link becomes code, or a binary file does, you read that and nothing says that there is code you haven't seen. The author of a Pull request can bring it about.

Found by the code review of MCP-0001's second pull request, where Claude was told the same. There the words are now “Its lines are not here: before or after the change it is a symbolic link.” The window needs something like it. Which of the two sides it is, the Core doesn't say (`NoHunks`), so APP-0008's plan either says “before or after” too or has the Core tell it. The test that holds the words is `crates/app/tests/panels/explanation.rs`.
