---
id: FU-0113
picked_up_by: ""
status: "open"
---

`test_given_two_stories_and_a_newer_main_when_called_at_once_then_both_are_made` failed once in CI, on a pull request with documents only (#175, git 2.56.1): `fatal: failed to read .git/worktrees/CORE-0002-layout/commondir: Success`. While one `git worktree add` writes its files, another one that starts at the same moment reads them half written and gives up. Then `development/scripts/new-worktree.sh` says `the worktree can't be made`, takes back what is its own and has to be called again, so nothing is lost. 48 runs of these tests in a cloud container, four at a time, with git 2.43.0, didn't show it again.

The cost is a red `check` now and then for a change that has nothing to do with it. What settles it: only one call of the script at a time does the `git worktree add`, by a lock that a call which was killed doesn't leave behind, on Linux and on a Mac. The script and its tests are under `development/scripts/`, so Stephen merges it.
