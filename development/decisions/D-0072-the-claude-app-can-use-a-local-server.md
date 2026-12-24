### D-72 The Claude app can use a local server [ENGINEERING 2026-12-24]

The spike MCP-0002 passed: the Claude app starts a local server over stdio and calls its tools. D-07 and D-20 stand, and SVC-0004 may start. Four things are now taken as given:

- **Two copies of the server run at once**, from the opening of the app until it is quit. `mcp` keeps nothing that a second copy would miss or spoil, and connects to the socket once for each call, as MCP-0001 says already.
- **The server ends when its stdin closes.** It needs no other sign.
- **A large answer doesn't come straight into the chat.** The app saves 100,000 bytes to a file, which Claude then has to read. So the tool `step` gives a large Step in parts, and each part says how to ask for the next (FU-0005). `mcp` makes the cut. The socket's messages stay as SVC-0004 has them, a whole Step in one, and MCP-0001's plan amends its acceptance line for `step`.
- **The name that a client gives is not a name for a reader.** The copy that is called names itself `local-agent-mode-` and the name of our server (FU-0022).

The findings are in `development/design/claude-app-spike.md`. The spike's code is deleted.

*Why:* All of it was seen in one run on Stephen's Mac mini. The size is a limit of one client, so the crate that serves that client deals with it. The first two cost nothing to respect, and a server that assumed it was alone would fail in a way that is hard to find.

*Way back:* If a later version of the app behaves otherwise, HUMAN-03 or MCP-0003 shows it, and the server is one crate. A desktop extension is another way to add the same server.
