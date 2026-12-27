---
id: FU-0022
picked_up_by: "MCP-0004"
status: "done: MCP-0001, D-99; MCP-0004"
---

What MCP-0002 found about the Claude app and MCP-0001's plan has to answer. MCP-0001 has answered all but the second point, which is MCP-0004's: the name in D-99, the ending in `crates/mcp/src/main.rs`, a saved answer among the known gaps of the threat model. The findings are in `development/design/claude-app-spike.md`, the decision is D-72.

- **The name of the writer.** An acceptance line shows Narration with “the name of the client that wrote it, as the client gave it”. The app's copy that is called says `local-agent-mode-` and the name of our server, so you would read something like `local-agent-mode-orrery` beside an explanation, not “Claude”. The plan says what is stored and what is shown.
- **Adding the server to the app.** A look before the run showed that Stephen already has a settings file. It may hold other servers and their keys, and MCP's own guide replaces the whole file. The spike changed it with a program that lists every gap first, keeps a copy and leaves the other entries alone. It is in the history at c58f07b, in `spikes/mcp/src/steps.rs` and `settings.rs`. HUMAN-03's steps need something as safe, or a desktop extension, which leaves the file alone. This point is MCP-0004's now (D-100).
- **Ending.** A read of stdin can't be cancelled in tokio, so a program with `#[tokio::main]` that ends its work on SIGTERM still hangs until its stdin closes. That was tried on Linux with tokio 1.55.0. `Runtime::shutdown_background` avoids it. `rmcp` 3.17.0 waits up to 5 seconds for calls in flight once stdin has closed.
- **Where a saved answer lies.** A large answer becomes a file, and its name suggests a machine other than the Mac. The threat model says already that source text leaves the machine under the app's terms. The research finds out whether this adds anything to that.

HUMAN-03 is done, on Dec 27, 2026: the server is in the settings on the Mac mini. With parts of the size that D-99 picked, the app saved no file.
