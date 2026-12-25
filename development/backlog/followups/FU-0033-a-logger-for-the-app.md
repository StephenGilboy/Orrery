---
id: FU-0033
picked_up_by: "APP-0005"
status: "open"
---

The workspace writes its log lines through the crate `log` (D-79), first the one that says a cache was moved aside. `log` hands them to whatever logger the program sets, and no program sets one yet, so they go nowhere.

APP-0005 says that the lines go to standard error. It needs a logger that writes each on one line with its fields (`Record::key_values`), and shows the workspace's own lines without all that egui, wgpu and winit write through the same crate. A text from outside comes in escaped by the crate that writes the line. MCP-0001 has a program of its own and needs the same. It has it now, in `crates/mcp/src/log.rs`: about 60 lines, with a test that a line stays one line. `app` can't use it from there, so APP-0005 writes its own or moves this one to where both can.
