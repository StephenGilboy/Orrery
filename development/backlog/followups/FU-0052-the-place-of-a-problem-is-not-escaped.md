---
id: FU-0052
picked_up_by: "APP-0004"
status: "done"
---

`Problem::place` in the Core promises a path "with odd bytes escaped". The problems of a tree keep to that. Those of a File with parse errors (`crates/service/src/snapshot/gathered.rs`) and those of manifests (`crates/index/src/packages/problems.rs`) have the path as it is.

The code review of SVC-0002 tried a File named `a`, a line break, U+202E and `b.rs`. Its problem had both characters in its place, so a list of problems could show a line that nobody wrote, or text turned around. Nothing shows or logs a place yet.

What would settle it: one way to write a path for a person to read, in the Core, which all three use. Or the promise goes, and whoever shows a place deals with it as with titles (FU-0031). APP-0004 is the first story that shows problems, if no story before it does.
