---
id: FU-0098
picked_up_by: "CORE-0011, IDX-0004, IDX-0005"
status: "done: IDX-0004, IDX-0005, CORE-0011"
---

CORE-0010 settled some things that the stories on top of it don't say yet (D-125).

- **CORE-0011 and CORE-0012** may add to `crates/core/tests/insides/mod.rs`, which has `claims_for_routed` before #565 by hand and the generator. It isn't in their `paths:`. A helper in there that one test file doesn't use is dead code in it, and the gate refuses that.
- **CORE-0011** finds a loop by `Symbol::Hexagon(Each::Loop)`. A crafted chain can leave 100,000 calls out, each with a long text, so it can't compare each with each other one.
- **IDX-0004 and IDX-0005** write a chain down once as a `CodeText` and give each call a `part` of it. They need a test of a condition that is only a list call, such as `if posts.iter().any(f)`, whose own text is `…` and whose lines are those of the condition, and one of a call that isn't of a name. When `Inside::new` refuses what they made, that is their mistake: they log the `InsideError`, which has no text from the File in it, and give NotUnderstood.

What settles it: each story takes its lines into its plan.
