---
id: FU-0154
picked_up_by: ""
status: "open"
---

What a step uses goes by names (D-119, D-172). A value that is changed where it lies keeps leading to the step that made it: after `let mut out = Vec::new(); out.push(f(a)); g(out)` the line of `g` goes to `Vec::new`, and none leads from `f` to `g`. The lines are true, but one is missing, and it can be the one that matters.

IDX-0006 counted how often a name is read that was bound with `let mut` and is never assigned again: 3,234 of 44,783 bound names that are read in Polyphony at bafd109 (7 in 100), in 628 of 5,189 Functions, and 9,068 of 81,892 in our own crates (11 in 100), in 1,450 of 5,869. Some of these are only read there.

What settles it: before the map draws the lines, someone looks at them on real Functions with such a value and decides. What it would take: a call on a name bound with `let mut`, `&mut name` as an argument, and an assignment to a part of it (`name.a = b`) count as if the name were assigned again, from its old value and from that step. Without types some of those only read. The place for it is where IDX-0006 deals with a name that is assigned again.
