---
id: FU-0075
picked_up_by: "MCP-0003"
status: "open"
---

`development/connect-claude.md` (MCP-0004) was written before the app could run, and nobody has gone through it on a Mac from start to end. MCP-0003 does that up to the step in the Claude app. What to look at:

- **How Orrery is opened.** Step 7 says “Open Orrery” and not how, because that is APP-0005's.
- **Where Polyphony lies.** Step 1 looks for it beside Orrery's folder, with the Commit of #538.
- **The program's path.** `check` and the entry are for `target/release/orrery-mcp`. If APP-0005 puts the app somewhere else, the server may belong there too.
- **The page's lines with the app closed.** On the Mac mini the two that look for the open app were run as written only while it was open. Without that part they were run too, and copied and put back.
- **A full part.** Whether part 1 of “The proof” in #538 is a full one, about 40,000 bytes.
