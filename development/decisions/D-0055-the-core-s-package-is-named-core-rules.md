### D-55 The Core's package is named core-rules [ENGINEERING 2026-12-23]

The Core stays in `crates/core`, and its Cargo package is named `core-rules`, so other crates write `core_rules::`. The other six packages have their folder's name.

*Why:* A dependency named `core` hides Rust's own `core`. Tried on Dec 23, 2026: a crate that depends on both `core` and `thiserror` does not compile, and does once the package is renamed. The plan's name for the crate is kept for the folder and in every document.

*Way back:* Any other name but `core` works as well.
