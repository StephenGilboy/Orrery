### D-69 The Rust version waits for Stephen too [ENGINEERING 2026-12-24]

`rust-toolchain.toml` joins the list of D-63: a pull request that changes it is treated like one that changes an owner path, and waits for Stephen. The rest of D-63 stands.

*Why:* The file picks the version of clippy, and so what the lints catch. An older version could let through what the gate refuses today, and the pull request's own green check would say nothing about it.

*Way back:* The one of D-63: drop it from the list once the merge script can tell a loosened rule from a tightened one.
