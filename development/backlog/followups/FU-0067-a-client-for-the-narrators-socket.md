---
id: FU-0067
picked_up_by: "MCP-0001"
status: "done: MCP-0001, D-99"
---

What the client of the socket has to know (SVC-0004, D-96).

- **A refused connection is closed at once.** Read the answer even if writing the message failed: it may be `busy`. Try again after a moment, because a place is let go only shortly after the connection before it was closed. After the answer the connection can end with an error in place of an end, if what the client wrote was never read (`ConnectionReset`, on Linux). On macOS setting a time limit on a connection that was closed already fails with `EINVAL`, which is no reason to give up reading. If the system itself refuses a connection, such as for too many open files, it ends with no answer at all.
- **One answer can be long.** Its lines are limited to 20 MB in memory, and as JSON they can be six times that if they are all control characters. The changes of a Step have no limit: 900,000 of them took 210 MB, in a Repository made for it.
- **A File without lines needs words** (this takes over what was left of FU-0064). `too_much` means that it has Hunks and that its lines are missing here. The seven of `no_hunks` mean that there are none: `binary`, `too_large`, `link`, `submodule`, `renamed`, `mode` and `empty`.
- **`words` can hold a path**, and what the caller itself sent, escaped: 63 KB of it gave 189 KB. It holds no other text from the Repository.
- **`line_too_long`** leaves the connection open: a line has at most `LINE_LIMIT` bytes before its newline, which holds Narration of the greatest length however it is escaped.
- **`opened_meanwhile`** means that another Pull request was opened while the Step was read. Asking again helps.
