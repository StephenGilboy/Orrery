### D-96 How the socket for the Narrator answers [ENGINEERING 2026-12-25]

**The form.** A message is one JSON object on a line, named by its field `message`, and nothing in it may be unknown. The answer is one line too: `answer` with what was asked for, or `refused` with a `reason` from a fixed list and `words`. A line has at most 65,536 bytes before its newline. What comes without a newline is no message.

**Which Pull request.** Every answer says of which one it is. Only `set_narration` and `move_marker` have to name it (D-53).

**The diff of a Step** holds at most 20,000,000 bytes of lines, counted as in D-94. The Files past that come with their changes and `too_much`. More than one diff may be made at a time. The changes themselves have no limit.

**A fifth connection** is told `busy` and closed. A place is let go when the thread behind it ends.

**The folder** has to belong to the user that Orrery runs as, and so has each folder of ours in it. The mode of somebody else's is not changed. Before the socket is bound the folder is only looked at: a mode that has changed since is a refusal.

**The lock file** stays when the app ends. The socket file goes only if it is still the one that was made.

Adds to D-50, D-52, D-53, D-91 and D-94.

*Why:* A client has to tell a busy app from one that isn't running, and a Pull request that isn't the open one from none at all. Nobody reads 500 MB of lines, and as JSON they could be 3 GB on one line. Four diffs of crafted Files at once took 3,070 MB with the limit of the window and 640 MB with this one, so none has to wait for another, and a checkout that hangs holds up only who asked. The largest Step of a real Pull request that we know has under 10,000 lines. For the changes it takes a Repository made for it: 900,000 of them took 210 MB for one answer and 1,130 MB for four. Removing the lock file would let two hold a lock on two files of one name.

*Way back:* `service::socket`, `service::folder` and `mcp`, which are built together. Nothing of it is stored.
