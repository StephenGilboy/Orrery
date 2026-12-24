### D-49 Marks are stored against a Step's key, not its number [ENGINEERING 2026-12-23]

A Step has a key: its Kind, and for code its System's root path, such as `code:crates/counterpoint`, `tests` or `paper-trail`. Walkthrough events name the key. Numbers are only what you see and type: a command takes a number and the Core turns it into a key. The Opened event carries the list of keys and, for each, what the Step holds: its Files' paths and the ranges of their Hunks. An Understood mark and a Narration count only while their Step holds exactly that. When a later Opened has the Step with other contents, or does not have it, both are gone, and they stay gone if the old contents return. The Marker is only a position: it stays on a Step whose contents changed, and goes to Step 1 if its Step is gone.

*Why:* The state file is never rebuilt. Milestone 1b puts “What it reaches” after “What changed”, which moves every later number, and a mark stored as 2 would then stand on a Step you never read. A key alone is not enough: if the Kind rules change, or Steps are split more finely, `tests` can hold Hunks you never saw. A mark lost costs one key press. A mark that says you understood what you never read can't be found again.

*Way back:* None is cheap once events are stored, so it is decided now.
