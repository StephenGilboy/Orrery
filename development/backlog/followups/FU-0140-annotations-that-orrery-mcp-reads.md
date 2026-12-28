---
id: FU-0140
picked_up_by: "MCP-0006"
status: "done: MCP-0006"
---

`orrery-mcp` reads the Annotations in the answer to `step` as they come: `AnnotationInStep` in `crates/service/src/socket/answer.rs` takes any number of them, words of any length, and any place. Whether the list or its count is there isn't looked at either. It does no harm today, because `orrery-mcp` gives none of them on.

Something else than Orrery can stand at the socket. For the Narration `orrery-mcp` refuses what the Core refuses, so such a program can't pass on a text that isn't flagged as generated, or one without end. Once the tools give Annotations on, the same has to hold for their number and their words.

What settles it: MCP-0006 refuses an answer with more than eight Annotations, with words that are too long or empty, and with a part whose last character is before its first, and tests each with an impostor in `crates/mcp/tests/server/security.rs`.
