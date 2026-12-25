### D-88 How a Snapshot is read [ENGINEERING 2026-12-25]

**Once for each content.** The Files of a Commit are sorted by blob and Indexer tag, the key of the cache (D-45). Each key is asked of the cache, read and parsed once, however many paths it has. The numbers of the log line count these contents, not paths, but for the number of Files.

**An Indexer can have no answer.** `Indexer::parse` gives none if it had no thread to parse on. That amends D-66, by which an Indexer can't fail. Such a File is in the Snapshot with its lines and no Functions, a problem names it, and nothing is stored, so the next Snapshot parses it. A File that was given up is an answer, with one error (D-77).

**A cache that fails** is given up for the rest of the Snapshot and for the next one with the same handle, which tells the same problem. Trying again could mean five seconds of waiting each time. The Snapshot is complete without it.

**A cache that another Orrery moved aside** can't be used any more. Each call takes the lock on the folder and compares the file at the name with the one that was opened, as the state file's calls do (D-84), by the same code. Both files share the lock. So a mark can wait for a batch to be stored: about 2 ms for a usual one, and 283 ms for two Files as dense as can be. The wait for that lock has no end of its own, as with the state file: another Orrery that is stopped while it holds the lock keeps every call waiting.

**Limits**
- *Functions*: 128 MB in all, which is what one listing may take (D-67). Each costs its path, its name and 100 bytes. A File's problem costs its path and 100 bytes from the same limit. A File that no longer fits keeps its lines, and one problem counts all such Files. A File further on that fits is still taken. A limit on the length of a path would not do: a File of 2 MB can hold 120,000 Functions, and a tree can name it at any number of paths.
- *Manifests*: 32 MB in all. Each costs its bytes, 1,000 more and ten times its path, because `find_packages` can give about ten problems with that path. A link, a submodule and one that is too large cost the same without the bytes, since each of them is a problem too. They are read from the root down. From the first that doesn't fit on, all are left out, and one problem counts them. `find_packages` isn't given those, or it would name each. So a workspace that lists such a folder says that this member has no manifest, and the problem beside it says why.
- *A batch*: contents are gathered, parsed and stored together. A batch ends with 64 of them, or as soon as it holds 64 MB, so it can go past that by one File. A parsed File counts as its names and 100 bytes a Function, one still to be parsed as 25 times its bytes. What the parser takes meanwhile isn't counted, nor is the text that the cache makes of a batch before it writes it, which is 38 to 57 MB for one File of 2 MB as dense as can be.

**Files without Functions are named.** The answer names the Files whose Functions are missing though there may be some. The Core can't tell them from Files that have none, and all Functions of the other Commit would read as added or removed.

**Threads.** A batch is parsed on as many threads as there are cores, 8 at most. The calling thread is one of them, and does it alone if there are no others to be had. The answer doesn't depend on which was first.

**What is not covered.** A short File made for it can take gigabytes in the parser (D-83, FU-0029), and threads multiply that: 15 KB of Rust took 745 MB alone, and four such Files at once 3 GB. 32 MB of manifests took about 0.5 GB for a moment, and 1.2 GB with one among them that is dear to read, because that comes on top of what the others hold. Time has no limit of its own.

**How much memory it takes.** The most a whole process held, in a release build on four cores:
- Polyphony: 60 to 66 MB the first time, 44 MB on one thread, and 24 MB the second time.
- Six TypeScript Files of 2 MB, a method on each line: 1.2 to 1.7 GB, 0.7 GB on one thread. One of them alone takes 0.4 GB, most of it in the parser. The size of a batch lets two or three of them be parsed at once, however many cores there are.
- 600 such Files of 40 KB: 0.3 GB. One File of 120,000 Functions at 100 paths: 0.3 GB. 1,507,142 manifests from under 1 KB of objects, as links or as files: 0.5 GB, half of it for the listing.

These are measurements, not limits.

Adds to D-13, D-44, D-45, D-79 and D-87.

*Why:* On Polyphony, 3,566 Files, the first Snapshot takes 5.5 s on one thread and 2.5 s on four. The second takes 0.1 s either way. One batch for everything would be faster still, but a small Repository could then hold gigabytes. Everything here is about Repositories that nobody has looked at yet.

*Way back:* The limits and the size of a batch are constants, and the threads are one function.
