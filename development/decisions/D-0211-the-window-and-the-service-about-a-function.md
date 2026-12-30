### D-211 What the window and the service tell each other about a Function [ENGINEERING 2026-12-30]

**Which map is open.** The window tells the service each time that changes, and the service keeps it in memory only, behind a lock of its own. That lock is held for one copy, with neither `turn` nor `shown` (D-92), and nothing is written, logged or announced. So the window waits for nothing, also while a command waits for the disk. The window tells it at the end of a frame, and when a Repository or a Pull request has opened. A map that the list of Commits, the diagnostics or About stands in front of is open, since closing them leads back to it.

**Asking about it.** `function_steps` with `null` for the Function answers for that one, with its path and its name. A message that leaves the field out is refused. If no map is open, or it is one of a Pull request that isn't open any more, the answer is `no_open_map`. The two Commits are what is compared (D-53). So after the same two were opened again, the map that was there last still answers until the window has the new one, which is about a frame. `explain_function` needs the path and the name, so an explanation goes to the Function that Claude read, wherever you are by then. No message can change which map is open.

**Whose call it is.** Orrery's own answer for a call goes before Claude's (D-201). If the code is in the Function itself, no Function is named. If it is in the same File, it is the Function there, under the path that the File has in that Commit, and for a moved Function under that of the File it came from. Otherwise it is the one that Claude names, for the version that the explanation is about.

**What is said, in the window.** The answer for an opened Function has its explanation: none, unreadable, one that doesn't fit, or all of it, as in D-210. That is so too if neither Commit can be taken apart. A Function that can't be read this time has none of these, since nobody knows then.

**A newer one.** The window compares what it has with the newest state in each frame, by the address of the one entry. If they differ, it is worked out anew from the steps that the window has, on a thread of its own, and nothing is read. The map, the step, the followed value and the focus stay. One is under way at a time for each opening of a map. If the system gives no thread, it is done on the window's.

Adds to D-92, D-96, D-176, D-185, D-198, D-201 and D-210.

*Why:* A command can wait for a disk, and a press that opens a map can't. A name in the message that you copy would be text from the Repository that Claude reads as your words (D-185), so the message is the same for each Function and Orrery has to know which one is meant. `serde` reads a field that is missing as `null`, and then a program that forgets it would explain another Function than it meant. Looking up what an explanation names took 34 ms for a File with 131,296 Functions, which is two frames. Asking for the Function again could take ten seconds, since the service keeps 64 of them and a program can push one out.

*Way back:* Nothing is stored. The socket and `mcp` are built together, and without the open map every message but the one with `null` is as before.
