---
id: FU-0005
picked_up_by: "MCP-0001"
status: "open"
---

The `step` tool returns every diff line of a Step in one answer. For #565 that is small. For one of Polyphony's large pull requests, such as #64 with 9,771 added lines, it may be more than the Claude app takes. MCP-0002 records what the app does with 1 MB of text. MCP-0001's plan reads that and either returns a Step in parts or says why it need not.

MCP-0002 has now tried it, on Dec 24, 2026. The app takes 1,000,000 bytes without losing any, but Claude doesn't get them in the chat: it gets an error and a saved file. 100,000 bytes went to a file as well, without the error. So a Step has to come in parts well below 100,000 bytes, each saying how to get the next (D-72). Where the limit lies was not measured.
