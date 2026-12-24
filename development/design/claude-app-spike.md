# What the Claude app does with a local server

MCP-0002, tried on Dec 24, 2026. It works: the Claude desktop app started a stub server of ours and called its one tool, `ping`, from two chats. D-72 holds what follows from it.

Stephen ran the steps once, on his Mac mini. The facts below come from the server's own log of that run and from what Claude wrote in the two chats. The stub, its log and the steps are in the history at c58f07b, under `spikes/mcp/` and in this file.

## Versions

| What | Version |
| --- | --- |
| macOS | 27.0.1, on Apple silicon |
| Claude app | 19.56994.1, read before and after the run |
| The stub | `rmcp` 3.17.0, built with Rust 1.100.1 |
| MCP, as agreed between the two | 2025-11-25, with the `initialize` handshake. The app didn't ask by the newer `server/discover` |

## What was found

| Question | Answer |
| --- | --- |
| Where is the settings file? | `~/Library/Application Support/Claude/claude_desktop_config.json`, under `mcpServers`. The app read our entry there when it was next opened |
| When does the app start a server? | When the app is opened, before any chat. The first call came 24 seconds later |
| When does it stop it? | When the app is quit. It closes the server's stdin, for all copies in the same millisecond. No SIGTERM was seen |
| How many copies run? | Two, a third of a second apart, both from the start until the app is quit. A second chat starts no other. One copy answered both chats. The other listed the tools and was never called |
| What does the app call itself? | One copy is told `claude-ai` 0.1.0, the other `local-agent-mode-orrery-ping` 1.0.0, which has our server's name in it. The second is the one that was called |
| A plain call | The text came back as sent |
| An answer after 90 seconds | It arrived, with no error and nothing cancelled |
| 100,000 bytes | Arrived whole, but not in the chat itself: it was saved to a file, and Claude read the first and last lines there |
| 1,000,000 bytes | The same, and this time reported as an error: “result (1,000,000 characters across 21,279 lines) exceeds maximum allowed tokens. Output has been saved to …”. The file had every byte |

## Not known

- **From which size on an answer goes to a file.** It is somewhere below 100,000 bytes. Nothing between 11 and 100,000 bytes was tried.
- **Where that file is.** Its path was in `/tmp/claude-tool-results/`, and its name began with `mcp-remote-devices-`. That reads as if the chat ran somewhere else and reached the server through the app, but it is a guess from a name.
- **Whether a second chat is answered while a call of the first is waiting.** The second chat's call came 46 seconds after the long one had ended. Nothing Orrery plans waits that long.
- **When the app gives up on a call.** 90 seconds is not too long. No longer one was tried.
- **What a later version of the app does.** This is one run of one version.
