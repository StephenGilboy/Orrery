---
id: FU-0076
picked_up_by: "none yet"
status: "open"
---

The macOS job keeps nothing between runs (D-105). Its first full run, on f7929c2, took 14 min 13 s: 2 min 51 s for clippy, 4 min 42 s for the build and 6 min 32 s for the tests, of which 3 min 36 s compiled. Most of the compiling is dependencies, optimised since PLAT-0008. The same two steps as in `check.yml` would save most of that, with a key of its own and Cargo's own folders (`target/debug/build`, `~/.cargo/registry`). GitHub keeps 10 GB for the repository in all, and the gate's cache takes a small part of it.

It waits because the job blocks nobody while `main` doesn't require it. It is due before `main` does, or when the job takes more than 20 minutes.
