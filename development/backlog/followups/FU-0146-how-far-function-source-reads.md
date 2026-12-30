---
id: FU-0146
picked_up_by: "MCP-0008"
status: "open"
---

`function_source` says that it reads a function "whether it changed or not". It reads those in files that a step gives, and no others. In the trial of MCP-0006 six Claudes called it 56 times, and 18 calls asked for a function that stands in another file, or for one that the source calls something else. The refusal doesn't say which of the two it was. Five of the six named it when they were asked what was unclear.

It waits because it does no harm: they went on, and told the user what they could not read. MCP-0008 changes the descriptions of four tools, so one sentence there would do, such as "It must stand in a file that step gives", and the same in the refusal.

**Corrected in MCP-0009 (2026-12-30):** `function_source` reads any Function of both Snapshots, whether a step gives its File or not. For #565 it gives `ScopeClaims::new` of `crates/counterpoint/src/claims.rs`, a File in no step. So the 18 calls had a path or a name that there is not, and a sentence such as "It must stand in a file that step gives" would be wrong. What is left for MCP-0008 is that the refusal doesn't say which of the two it was, and that nothing helps to find a Function in another File.
