### D-100 Adding the server to the Claude app is a story of its own [ENGINEERING 2026-12-25]

MCP-0001 is split. It keeps the client of the socket, the six tools and all its lines but the task “The steps for HUMAN-03”. MCP-0004, “Add Orrery to the Claude app”, has that task: `development/connect-claude.md`, and a command that checks what must be in place. It comes after MCP-0001, and MCP-0003 waits for it. That makes forty-three stories.

Orrery only reads the Claude app's settings file and never writes it. Stephen adds one entry by hand, after a copy.

Adds to D-40.

*Why:* With the steps, MCP-0001 would have been four pull requests, and a story has three at the most. The file can hold other servers' keys. The spike's program that wrote it took about half of 1,400 lines to do so safely, and it was needed once. An entry of five lines is short enough to paste, and a command that only reads can say whether it is right.

*Way back:* A command that writes the entry, as the spike had at c58f07b, or a desktop extension, which leaves the file alone.
