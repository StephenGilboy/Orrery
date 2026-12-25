---
id: FU-0034
picked_up_by: "STO-0002"
status: "done"
---

The state file needs most of what STO-0001 found out for the cache. It is in `crates/store/src/cache/file.rs`, D-79 and the plan of STO-0001:

- the folder resolved before SQLite opens the file without following links, a look at what stands at the path before the mode is set, and mode 0600;
- the lock on the folder while a file is opened, moved or made;
- a new file made in place from an empty one, because SQLite plays a journal that a crash left into any database that later has its name;
- the length of the file, which SQLite doesn't compare to the last byte, and `integrity_check` rather than `quick_check`;
- which of SQLite's errors mean damage, and that one from a file in use doesn't.

STO-0002's `paths` leave out `src/cache/`. Its plan says whether the two share this code, in a module of their own, and widens the paths for that. Three things differ. The state file is never made again, so a newer schema is refused and an older one migrated. A damaged one is kept under a name that no later one takes. And a hot journal beside it is part of it: moving the file without its journal loses what the journal would have put right.
