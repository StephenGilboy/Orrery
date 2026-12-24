---
id: FU-0021
picked_up_by: "PLAT-0008"
status: "open"
---

PLAT-0008 adds a job to CI that builds the workspace on macOS. It doesn't run the tests. On Dec 24, 2026, the first run of MCP-0002's spike on a Mac failed one test that passes on Linux: a temporary folder there has two spellings, `/var/...` and `/private/var/...`. A build would not have shown it. The crates `git`, `store` and `service` work with paths and temporary folders too. PLAT-0008's plan says whether the job also runs `cargo test --workspace`, and if not, why.
