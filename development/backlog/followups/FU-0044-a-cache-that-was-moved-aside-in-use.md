---
id: FU-0044
picked_up_by: "SVC-0002"
status: "done: SVC-0002, D-88"
---

An Orrery that still has a cache open which another one moved aside can spoil the new cache. The review of STO-0002 found this for the state file (D-84), and the cache is opened by the same code.

SQLite finds a journal by its name, and `cache.sqlite-journal` then belongs to the new file. If the old handle reads while a write to the new file is under way or was cut off, SQLite plays that journal into the old file and deletes it. If that write was cut off, or is cut off before it ends, the new file is left with half of it, and such a file can pass for a sound one. If it ends, the writer gets an error though all was written. For the state file this was seen to happen; for the cache nobody has tried it.

It takes two Orrerys on one Repository, a cache that one of them can't use, such as after an update, and that timing. Nothing is lost for good, because a cache can be made again. But the map could show wrong Functions until `cache.sqlite` is deleted.

To settle it: `Cache::get` and `put` do what the state file's calls do, `InUse::hold` in `crates/store/src/state/file.rs`. They take the lock on the folder, compare the file at the name with the one that was opened, and give `CacheUnavailable` if it is another. That part would move to `crates/store/src/file/`. The tests in `crates/store/tests/state.rs` that try each call can be copied. SVC-0002 is the first to use the cache, so its plan widens the paths for this or says why it can wait.
