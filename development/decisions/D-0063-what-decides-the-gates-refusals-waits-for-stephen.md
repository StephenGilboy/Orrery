### D-63 What decides the gate's refusals waits for Stephen [ENGINEERING 2026-12-24]

`development/gate/`, `clippy.toml` and the lint tables of the workspace's `Cargo.toml` decide what the gate refuses. A pull request that changes one of them is treated like one that changes an owner path, and waits for Stephen. A change to the rest of `Cargo.toml`, such as a new dependency, is not one: the merge script compares the lint tables on both sides.

*Why:* `check.sh` waits for him, and it only calls these files. An agent could loosen a rule there, and its own green check would say nothing about it.

*Way back:* Drop them from the list once the merge script can tell a loosened rule from a tightened one.
