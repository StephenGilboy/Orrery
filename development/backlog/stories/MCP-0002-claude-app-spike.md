---
id: MCP-0002
context: mcp
epic: MCP
title: "Spike: one tool called from the Claude app"
status: done
type: spike
wave: 2
branch: story/MCP-0002-claude-app-spike
model_tier: mid
paths:
  - "spikes/mcp/**"
  - development/design/claude-app-spike.md
depends_on: [PLAT-0009]
decisions: [D-07, D-20, D-23, D-40, D-43]
blocked_by_oq: []
acceptance:
  - "A server built from spikes/mcp/ offers one tool, ping, over stdio, and a test calls it through an in-memory MCP client and gets back the text it sent"
  - "The Claude desktop app on Stephen's Mac lists the tool, and one call from a chat returns the text (HUMAN-06)"
  - "A one-page note records the versions, where the app's settings file is, when the app starts and stops the server, and the name the app gives for itself, and how many copies of the server run with two chats open"
  - "The note records what the app does when the tool takes 90 seconds to answer, and when it answers with 100,000 bytes and with 1 MB of text"
  - "`setup` lists every gap before it changes anything, and adds the server to the app's settings file with every other entry kept; `remove` takes out only that server"
  - "The last pull request records the outcome as a decision and deletes spikes/mcp/; a fail goes to Stephen, and SVC-0004 does not start"
tasks:
  - "The stub server and its test"
  - "The steps for HUMAN-06, with a check up front"
  - "The note, the decision and the deletion"
---

## Intent
The Narrator rests on the Claude app starting a local server and calling its tools, and nobody has tried it for Orrery. One stub tool finds out at the start of the slice, not at its end.

## Interface
The tool takes a text, a number of seconds to wait and a number of bytes to answer with, so one tool answers all the questions.

## Notes
- Throwaway code with its own manifest, outside the workspace, like APP-0001's. It reads nothing from any Repository and opens no socket.
- HUMAN-06, about 5 minutes: Stephen adds the server to the Claude app on the Mac where he will use it, asks Claude in one message to call `ping` four times and in a second chat once, with the messages the note gives, and says what came back. The builder writes the exact steps, and builds and starts the server on the Mac mini first (D-43).
- Two pull requests: the spike, then the outcome and the deletion.
- Its answers feed the plans of SVC-0004 and MCP-0001, and FU-0005.

## Out of scope
Any tool the Narrator keeps.
