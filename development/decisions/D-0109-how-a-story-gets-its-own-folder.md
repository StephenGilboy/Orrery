### D-109 How a story gets its own folder [ENGINEERING 2026-12-26]

`development/scripts/new-worktree.sh` makes `.worktrees/<branch>` in the main checkout of the repository that the script itself is in, wherever it is called from. What a caller's `GIT_DIR` or the like says doesn't count; settings that a caller passes to git still do. The new branch starts at the commit that is `main` on origin at that moment and has no upstream. The script doesn't move the local `origin/main`.

A branch that is only on origin counts as already there. A name for a branch holds only letters, digits and `. _ / -`, and isn't one that git could take for something else, such as `origin/main` or `HEAD`.

The folder and the branch are each claimed in a step that fails if it is there. After a failure or an interruption the script takes back what it claimed, and nothing else. A file that someone else put in the folder before git filled it stays, and so does the branch once it has a Commit of its own; the script then says what is left. A `kill -9` of the script, or of git while it writes the branch, can leave something without a word.

*Why:* On one machine Polyphony and Orrery both have a story PLAT-0005, and Polyphony's script answers for the folder it is called in. It also makes one worktree inside another, gives the new branch `main` as its upstream, and leaves a branch behind when git fails halfway. Two builders who fetch into `origin/main` at once fail in turn.

*Way back:* Polyphony's `new-worktree.sh`, 54 lines, does the same without these precautions.
