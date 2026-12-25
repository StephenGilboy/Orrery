### D-88 How a Snapshot is read [ENGINEERING 2026-12-25]

**Once for each content.** The Files of a Commit are sorted by blob and Indexer tag, the key of the cache (D-45). Each key is asked of the cache, read and parsed once, however many paths it has. The numbers of the log line count these contents, not paths, but for the number of Files.

**An Indexer can have no answer.** `Indexer::parse` gives none if it had no thread to parse on. That amends D-66, by which an Indexer can't fail. Such a File is in the Snapshot with its lines and no Functions, a problem names it, and nothing is stored, so the next Snapshot parses it. A File that was given up is an answer, with one error (D-77).

**A cache that fails** is given up for the rest of the Snapshot and for the next one with the same handle, which tells the same problem. Trying again could mean five seconds of waiting each time. The Snapshot is complete without it.

**A cache that another Orrery moved aside** can't be used any more. Each call takes the lock on the folder and compares the file at the name with the one that was opened, as the state file's calls do (D-84), by the same code. Both files share the lock. So a mark can wait for a batch to be stored: about 2 ms for a usual one, and 283 ms for two Files as dense as can be.

**Limits**
- *Functions*: 128 MB in all, which is what one listing may take (D-67). Each costs its path, its name and 100 bytes. A File's problem costs its path and 100 bytes from the same limit. A File that no longer fits keeps its lines, and one problem counts all such Files. A File further on that fits is still taken. A limit on the length of a path would not do: a File of 2 MB can hold 120,000 Functions, and a tree can name it at any number of paths.
- *Manifests*: 32 MB in all. Each costs its bytes, 1,000 more and ten times its path, because `find_packages` can give about ten problems with that path. They are read from the root down. From the first that doesn't fit on, none is read, and one problem counts them.
- *A batch*: contents are gathered, parsed and stored together, 64 at the most, and no more than 64 MB. A parsed File counts as its names and 100 bytes a Function, one still to be parsed as 25 times its bytes.

**Files without Functions are named.** The answer names the Files whose Functions are missing though there may be some. The Core can't tell them from Files that have none, and all Functions of the other Commit would read as added or removed.

**Threads.** A batch is parsed on as many threads as there are cores, 8 at most. The calling thread is one of them, and does it alone if there are no others to be had. The answer doesn't depend on which was first.

**What is not covered.** A short File made for it can take gigabytes in the parser (D-83, FU-0029), and threads multiply that: 15 KB of Rust took 745 MB alone, and four such Files at once 3 GB. 32 MB of manifests took about 0.5 GB for a moment. Time has no limit of its own.

Adds to D-13, D-44, D-45, D-79 and D-87.

*Why:* On Polyphony, 3,566 Files, the first Snapshot takes 7 s on one thread and 2 s on four. The second takes 0.05 s either way. One batch for everything would be faster still, but a small Repository could then hold gigabytes. Everything here is about Repositories that nobody has looked at yet.

*Way back:* The limits and the size of a batch are constants, and the threads are one function.
