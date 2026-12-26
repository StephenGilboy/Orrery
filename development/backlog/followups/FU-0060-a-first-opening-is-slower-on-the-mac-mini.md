---
id: FU-0060
picked_up_by: "SVC-0007"
status: "done"
---

With an empty cache, a Pull request of Polyphony opens more slowly on the Mac mini than in a cloud container, and nobody knows why. Stephen will feel it there first. Both ran `check-real.sh`, a release build, on Dec 25, 2026. The container has 4 cores. Its numbers are the first run's in the notes of PLAT-0003, from before the code review's fixes, which changed nothing that is timed. The Mac mini ran 349059e. It has an Apple M4 with 10 cores, 4 performance and 6 efficiency, 16 GB and macOS 27.0.1. That was one run, with the clone probably in the system's memory.

| | Container, cold | of it git, index, core | warm | Mac mini, cold | of it git, index, core | warm |
| --- | --- | --- | --- | --- | --- | --- |
| #565 | 2,007 ms | 12, 1,991, 3 | 141 ms | 3,346 ms | 10, 3,308, 27 | 182 ms |
| #538 | 2,192 ms | 21, 2,167, 3 | 162 ms | 3,605 ms | 9, 3,569, 25 | 191 ms |
| #64 | 809 ms | 18, 787, 3 | 57 ms | 911 ms | 11, 873, 26 | 53 ms |
| The checkout of #565 alone | 1,697 ms | | 63 ms | 3,144 ms | | 86 ms |

Nearly all of the difference is in the stage index, which reads, parses and stores the contents that the cache lacks, in batches of up to 64.

**Guesses, none of them tested**
- *Storing.* Each batch is a transaction of its own, and has to reach the disk. A full flush of the disk's own cache (`fullfsync`) would explain a lot, but the code asks for it only for the state file (`crates/store/src/state/file.rs`), not for the cache. So it would have to be the plain sync that is slow. For the 25 ms of the stage core, which writes the state file, the full flush does fit.
- *Threads.* A batch is parsed on up to 8 threads (D-88), and this Mac has 4 performance cores. A batch ends with its slowest thread, which may be on an efficiency core.

**How to tell them apart:** time the reading, the parsing and the storing of the batches separately, on the Mac mini, and run it again with 4 threads. `SnapshotRun` could carry these times and the log line show them. That is in `crates/service`. The plan of APP-0005 left it for a story of its own, since it is measured with `check-real.sh` and needs no window.

**Done** by SVC-0007 (D-115). Neither guess was right. The guard of D-77 reads the parser's log, and on macOS the threads hold each other up in formatting it. Files are now parsed without the log first, and #565 opens in 0.8 s on the Mac mini with an empty cache. The three times are not in `SnapshotRun`: they were needed once, and the numbers are in the notes of SVC-0007.
