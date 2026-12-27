---
id: FU-0005
picked_up_by: "MCP-0001"
status: "done: MCP-0001, D-99"
---

The `step` tool returns every diff line of a Step in one answer. For #565 that is small. For one of Polyphony's large pull requests, such as #64 with 9,771 added lines, it may be more than the Claude app takes. MCP-0002 records what the app does with 1 MB of text. MCP-0001's plan reads that and either returns a Step in parts or says why it need not.

MCP-0002 has now tried it, on Dec 24, 2026. The app takes 1,000,000 bytes without losing any, but Claude doesn't get them in the chat: it gets an error and a saved file. 100,000 bytes went to a file as well, without the error. So `mcp` cuts a large Step into parts, each saying how to ask for the next, and the socket still gives it whole (D-72). MCP-0001's plan amends its acceptance line for `step` and picks the size. Where the app's limit lies was not measured, only that it is below 100,000 bytes, so the size it picks is a guess until HUMAN-03, whose steps should ask for one full part.

Settled at HUMAN-03 on Dec 26, 2026: the app took a full part, about 40,000 bytes, straight into the chat, with no saved file. It was the first of 3 parts of a Step of #538. The size that D-99 picked holds. Where between that and 100,000 bytes the app's limit lies is still not measured.
