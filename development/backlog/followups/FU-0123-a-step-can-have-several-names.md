---
id: FU-0123
picked_up_by: "IDX-0007"
status: "open"
---

Two cases of D-151 matter to whoever follows names through a TypeScript Function, and IDX-0007 doesn't name them yet.

- A step can stand beside several names: `const x = (y = f())` gives `x = y` to the step `f`, so a use of either leads to it.
- `x ??= f()`, `x ||= f()` and `x &&= f()` are decisions with `f` on one way. Below them a use of `x` leads to `f` and to the step that gave `x` before, as it does behind an `if` without an `else`.

What settles it: IDX-0007's plan takes both in, with a test for each.
