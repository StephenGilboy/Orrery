---
id: FU-0064
picked_up_by: "SVC-0004"
status: "done: SVC-0004, D-96"
---

A File in the diff of a Step can come without lines, for a reason (SVC-0005, FU-0063). The socket hands the reason on as it is, so that Claude knows that lines are missing and doesn't take the File for one that hardly changed. Most of all `TooMuch`: the File has Hunks and its lines weren't given (D-94). MCP-0001 says it in words in the answer of `step`.

The limit is for one answer, about 500 MB and up to 1.4 GB for the whole process with what the allocator adds. No query waits for another, so four connections and the window can each hold one. SVC-0004's plan says whether it lets more than one diff be made at a time.
