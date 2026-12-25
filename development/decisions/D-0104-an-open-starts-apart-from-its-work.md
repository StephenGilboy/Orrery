### D-104 An open starts apart from its work [ENGINEERING 2026-12-25]

Each open comes in two halves. The start takes the number of D-92 and gives back a value. Running that value does the work, on any thread and once at most. The opens in one call are a start and a run.

**A start** looks at no folder and no Commit. A Pull request copies the open Repository in the same hold of the lock in which it drops what started before it and takes its number, so it opens in the Repository that was open when it started. With none open the start refuses it, and it drops nothing. A start can wait while something is stored, for up to five seconds.

**A run** is what the whole open was before. One that was dropped before it is run does its work all the same and then says that it was called off, as one does that is dropped in the middle.

**The log and the listener** hear of an open when its run ends, or when its start is refused. The duration counts from the start, with the time in between, because that is how long you waited.

**One that is never run** shows and stores nothing, and has no line in the log. A Pull request has dropped what started before it all the same, and letting it go doesn't bring that back.

Adds to D-92, D-97 and D-101.

*Why:* Two threads can begin in either order. One thread can start the opens in the order you asked for them, while each does its work on a thread of its own, where it can block for good. A queue inside the service was the alternative, with threads that nobody holds.

*Way back:* Put the halves together again. It is all in `service::api::commands`.
