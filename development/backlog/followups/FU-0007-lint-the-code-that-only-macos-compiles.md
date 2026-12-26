---
id: FU-0007
picked_up_by: "PLAT-0008"
status: "done: PLAT-0008, D-105"
---

Clippy runs in the gate's Linux container, so it never sees code under `cfg(target_os = "macos")`. The process ban reads the source text and does see it, and rustc refuses `unsafe` there as soon as something builds on macOS. `unwrap`, `expect` and `panic!` in such code pass unseen. It waits because there is no such code yet and no macOS job. If PLAT-0008's job runs `cargo clippy` with the gate's flags instead of only building, that closes it.
