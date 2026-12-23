### D-53 Every answer and command names its Pull request [ENGINEERING 2026-12-23]

A Pull request's id is its base and head Commit ids. Every answer to the window or the Narrator carries it, and every command that writes must send it back. A command whose id is not the open Pull request's returns `NotOpen` and changes nothing.

*Why:* Claude may read one Pull request while you open another. Without the id, its Narration would land on Step 1 of the wrong one, and nothing could tell.

*Way back:* Not one to reverse.
