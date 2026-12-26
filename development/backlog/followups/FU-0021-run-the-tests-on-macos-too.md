---
id: FU-0021
picked_up_by: "PLAT-0008"
status: "done: PLAT-0008, D-105"
---

PLAT-0008 adds a job to CI that builds the workspace on macOS. It doesn't run the tests. On Dec 24, 2026, the first run of MCP-0002's spike on a Mac failed one test that passes on Linux: a temporary folder there has two spellings, `/var/...` and `/private/var/...`. A build would not have shown it. The crate `git` works with paths and temporary folders too, and `store` and `service` will.

PLAT-0008 lists running the tests on macOS as out of scope, because stored images are compared only in the pinned container. That is a reason to leave out the tests with images, not the others. Its plan says whether the job runs the tests of the crates without images, and if not, why.
