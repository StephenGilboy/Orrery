---
id: FU-0123
picked_up_by: "IDX-0007"
status: "done: IDX-0007"
---

Two cases of D-151 matter to whoever follows names through a TypeScript Function, and IDX-0007 doesn't name them yet.

- A step can stand beside several names: `const x = (y = f())` gives `x = y` to the step `f`, so a use of either leads to it.
- `x ??= f()`, `x ||= f()` and `x &&= f()` are decisions with `f` on one way. Below them a use of `x` leads to `f` and to the step that gave `x` before, as it does behind an `if` without an `else`.

The last review of IDX-0005 asked for a few tests of what comes out right today. IDX-0007 changes that test file next, so they go with it:
- `f(a ? () => g(1) : h);`: the closure isn't given to `f`, so it is a cube `closure` with `g` in it on `yes`. A `taker` that stays in `Context::inside` fails no test yet.
- `switch (a) { default: case 1: f(); }` has the one way `default, 1`.
- Three texts of IDX-0003 with calls that the test over all its strings leaves out: `a(b<c, d>(e), b<c, d>e);`, `const a = <T,>(b: T, c?: d): T => e(b, (f) => f < c, g<h, i>(j));` and `it('a', async () => { expect(await b<C>(d)).toBe(1); });`.

What IDX-0006 left for TypeScript, all of it in `typescript.rs` and `grammar.rs` but for the last:
- `follows_names` says no until names, patterns and assignments are there: `names_in`, `assigned` and `is_bound_by_pattern`.
- `break`, `continue`, `return` and `throw` are still a `Form::GiveBack`. They have to become a `Form::Leave`, and loops and blocks need their labels.
- A `switch` without a `default` may run none of its ways, and one way can run on into the next. `Form::Decide` can't say either yet.
- `var` means something in the whole Function, also above its line; the scopes of `names.rs` begin at the line.
- An assignment inside a condition can give a line too many (D-172, 8), and is more common here than in Rust.

What settles it: IDX-0007's plan takes all of it in, with a test for each.
