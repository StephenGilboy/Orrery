---
id: FU-0046
picked_up_by: "SVC-0002"
status: "done: SVC-0002, D-88"
---

Every `FunctionId` holds its own copy of its File's path, and a `RepoPath` has no limit. A File with very many Functions and a very long path therefore takes much memory.

The code review of CORE-0009 measured a File of 99,950 changed Functions in a release build. The whole process peaked at 91 MB with a path of 4 bytes, and at 1,586 MB with one of 3,943 bytes. Listing the changes and putting the lines together added 1 MB to that.

SVC-0002 is the first story that gives the Functions of a real Repository their paths. It either sets a limit on the length of a path, and reports a File past it as a problem (D-44), or says why that can wait. The Functions of a File could also share one path, but that changes the model in `crates/core`, which is outside SVC-0002's paths.
