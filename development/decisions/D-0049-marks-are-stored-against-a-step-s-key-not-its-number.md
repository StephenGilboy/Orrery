### D-49 Marks are stored against a Step's key, not its number [ENGINEERING 2026-12-23]

A Step has a key: its Kind, and for code its System's root path, such as `code:crates/counterpoint`, `tests` or `paper-trail`. Walkthrough events name the key. Numbers are only what you see and type: a command takes a number and the Core turns it into a key. The Opened event carries the list of keys. Opening a Pull request again after the Steps have changed keeps the marks on the Steps that still exist and puts the Marker on Step 1 if its Step is gone.

*Why:* The state file is never rebuilt. Milestone 1b puts “What it reaches” after “What changed”, which moves every later number, and a mark stored as 2 would then stand on a Step you never read.

*Way back:* None is cheap once events are stored, so it is decided now.
