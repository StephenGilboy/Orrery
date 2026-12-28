---
id: FU-0123
picked_up_by: "IDX-0007"
status: "open"
---

Two cases of D-151 matter to whoever follows names through a TypeScript Function, and IDX-0007 doesn't name them yet.

- A step can stand beside several names: `const x = (y = f())` gives `x = y` to the step `f`, so a use of either leads to it.
- `x ??= f()`, `x ||= f()` and `x &&= f()` are decisions with `f` on one way. Below them a use of `x` leads to `f` and to the step that gave `x` before, as it does behind an `if` without an `else`.

The last review of IDX-0005 asked for a few tests of what comes out right today. IDX-0007 changes that test file next, so they go with it:
- `f(a ? () => g(1) : h);`: the closure isn't given to `f`, so it is a cube `closure` with `g` in it on `yes`. A `taker` that stays in `Context::inside` fails no test yet.
- `switch (a) { default: case 1: f(); }` has the one way `default, 1`.
- Three texts of IDX-0003 with calls that the test over all its strings leaves out: `a(b<c, d>(e), b<c, d>e);`, `const a = <T,>(b: T, c?: d): T => e(b, (f) => f < c, g<h, i>(j));` and `it('a', async () => { expect(await b<C>(d)).toBe(1); });`.

What settles it: IDX-0007's plan takes all of it in, with a test for each.
