---
id: FU-0015
picked_up_by: ""
status: "open"
---

A listing has a budget for the bytes its trees hold, not for the work of unpacking them (D-67). A tree of 29 bytes can be stored as a delta against one of 100 MB, and each read unpacks both. The plan review of GIT-0003 built a pack of 103 KB that would keep one listing busy for about 15 hours, reckoned from 300 reads that took 16 seconds.

A short id has no limit either: every object that shares it is unpacked. The code review made 150 blobs of 2 MB that share four digits, 612 KB on disk, and looking those digits up took 0.3 seconds.

A time limit in `git` would also refuse a sound Repository on a slow disk. In SVC-0003 an open can be called off. That drops its result, but the listing would run on. What would settle it: `Repository::tree` is told whether it was called off and looks between two reads. That needs `crates/git/src/repo/**` in the paths of the story that does it.

SVC-0003 left it open (D-92). A dropped open holds no lock, so nothing waits for it, and it costs threads and memory until it ends. To stop it is a story of its own, with FU-0029.
