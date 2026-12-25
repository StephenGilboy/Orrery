---
id: FU-0043
picked_up_by: "SVC-0003"
status: "done: SVC-0003, D-92"
---

`State::events` passes over a row that can't be read, and counts it: an Opened by itself, everything else together (D-84). SVC-0003 says what you are told.

An Opened that can't be read is the worse one. Without the first, what was marked before the next one counts for nothing. Without a later one, a mark that it cleared comes back if the old contents did. Nothing replaces an Opened, so its count never goes away.
