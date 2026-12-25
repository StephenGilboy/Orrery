### D-92 How commands are run [ENGINEERING 2026-12-25]

**Two locks.** One belongs to whoever changes something and covers the state file. The other holds what is shown and is only ever held to copy or swap it, so a read never waits for a disk.

**Opening holds neither.** Every open, of a Repository or a Pull request, takes the next number when it starts. When it is done, its result counts only if its number wasn't dropped in the meantime. Then it is stored and shown in one go. A dropped one writes no event and changes nothing that is shown.

| | drops |
| --- | --- |
| A Pull request starts to open | every open that started before it |
| A call off | every open that has started |
| A Repository has opened | every open that started before it |
| A Repository starts to open, or fails to | nothing |

A Pull request that is asked for when no Repository is open is refused and drops nothing. A Repository that has opened closes the Pull request that was open. What was dropped runs on until it ends (FU-0015, FU-0029).

**A state file that can't be used** doesn't close the Pull request. The Marker still moves, and its place is forgotten. Understood and Narration are refused with `NotKept`. That lasts until the Pull request is opened again, also if only one write failed while it was opened.

**Events that can't be read** give a warning with their counts at each opening. The marks are taken as they come out, and may be wrong.

**What was opened last** is written when a Pull request opens, and when a Repository opens that isn't the one it names. If it can't be written, that is a line in the log.

**The listener** is called once after each accepted command, with no lock held, and is given nothing.

Adds to D-49, D-50, D-52, D-53, D-84 and D-89.

*Why:* An open takes seconds, and one made for it takes hours, so nothing may wait for it. A mark that is shown and not stored would be believed. A mark stored without its Opened counts for nothing after a restart (D-82). But without the Marker you couldn't get past Step 1.

*Way back:* It is all in `service::api`, and nothing in what is stored changes.
