---
id: FU-0181
picked_up_by: ""
status: "open"
---

At a stop inside a loop, a list call or a way, the name under which it gets the value isn't lit in the code (D-193): `r` in `for (const r of rows(slug)) { m(r); }`, `z` in `.map((z) => q(z))`, `y` in `if let Some(y) = f(slug)`. The list doesn't have these names. A way's answer holds its pattern, but a loop's header and a closure's parameters are nowhere. The same goes for a second name, `const alias = slug`.

What would settle it: whether anyone misses it when walking through a loop, such as the one in `readR2` of #538 (APP-0034, part 3). If so, the Indexers give each step the names that it hands inward, beside `bound_to`, since they know them already for the lines of use.
