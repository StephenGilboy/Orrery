---
id: FU-0061
picked_up_by: PLAT-0006
status: "done: PLAT-0006"
---

The code review of PLAT-0002 found three things that the backlog lint lets through. None makes a wrong story look right.

- `scoreboard.py` looks for the line `status: done` in the whole story file and the lint looks for the field. A story that quotes that line on its own in its text would count as done on the scoreboard only. No story does.
- A title that holds the end marker of the readiness table is written into it by `--write`, and every run after that fails.
- The same id twice in `depends_on` passes, and the table names it twice.

They wait because nobody writes them by accident, and a change under `development/scripts/` waits for Stephen. PLAT-0006 changes `scoreboard.py` and uses the lint's reader, so it can have the scoreboard read the field through that reader. The other two need a line each in `backlog-lint.py`, which its paths would have to name.
