---
id: FU-0168
picked_up_by: ""
status: "open"
---

A `break`, `continue` or `return` that leaves a `try` runs its `finally` first. If that gives a name another value, the name has that one where the jump goes on. Orrery hands on the value from before the `finally`, which is a wrong line (D-178, 7): in `for (;;) { try { x = f(); break; } finally { x = g(); } } h(x)` `h` gets a line from `f`, and it uses `g`.

A `finally` that always leaves takes the place of a jump out of its `try`. That jump still counts, so a name can have a line too many behind the loop that it goes to. The way that ends in the jump says that it leaves what the jump goes to as well (D-179, 5): in `for (;;) { try { if (c) { return 1; } } finally { continue; } }` that the call ends, and it goes on.

Polyphony at 60c6eb6 has 82 `finally` and no assignment to a name in one, so nothing shows it today.

What would settle it: a jump waits at a `finally`, as it does at a loop (`further` in `names.rs`), and goes on with what the `finally` gives. To be picked up if a Function is found in which it matters.
