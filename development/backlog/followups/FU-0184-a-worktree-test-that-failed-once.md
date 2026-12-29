---
id: FU-0184
picked_up_by: ""
status: "open"
---

`test_given_an_interruption_when_the_files_are_written_then_all_is_taken_back` in `development/scripts/tests/worktree/test_worktree.py` failed once in the gate, on Dec 29, 2026, in the case `closed terminal`. The script went on after SIGHUP and ended with 0, and the worktree was there. Tests of the app ran beside it on the same four cores. The suite passed by itself, twice, right after.

It waits because it was seen once, and because the scripts are Stephen's to merge.

What settles it: run the test many times over on a busy machine. The hook that the test waits for sleeps for one second, so if the signal comes later than that the files are written and nothing is left to interrupt. If that is it, the hook has to wait until the script is stopped.
