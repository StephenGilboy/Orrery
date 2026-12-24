### D-72 The Claude app can use a local server [ENGINEERING 2026-12-24]

The spike MCP-0002 passed: the Claude app starts a local server over stdio and calls its tools. D-07 and D-20 stand, and SVC-0004 may start. Four things are now taken as given:

- **Two copies of the server run at once**, from the opening of the app until it is quit. `mcp` keeps nothing that a second copy would miss or spoil, and connects to the socket once for each call, as MCP-0001 says already.
- **The server ends when its stdin closes.** It needs no other sign.
- **A large answer is not read in the chat.** The app hands 100,000 bytes over as a saved file. `step` therefore has a limit on its answer that is well below that, and says how to get the rest (FU-0005).
- **The name that a client gives is not a name for a reader.** The copy that is called names itself `local-agent-mode-` and the name of our server (FU-0022).

The findings are in `development/design/claude-app-spike.md`. The spike's code is deleted.

*Why:* All of it was seen in one run on Stephen's Mac mini. The first two cost nothing to respect, and a server that assumed it was alone would fail in a way that is hard to find.

*Way back:* If a later version of the app behaves otherwise, HUMAN-03 or MCP-0003 shows it, and the server is one crate. A desktop extension is another way to add the same server.
