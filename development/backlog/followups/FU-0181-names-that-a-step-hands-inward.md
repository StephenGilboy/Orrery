---
id: FU-0181
picked_up_by: ""
status: "open"
---

At a stop inside a loop, a list call or a way, the name under which it gets the value isn't lit in the code (D-193): `r` in `for (const r of rows(slug)) { m(r); }`, `z` in `.map((z) => q(z))`, `y` in `if let Some(y) = f(slug)`. The list doesn't have these names. A way's answer holds its pattern, but a loop's header and a closure's parameters are nowhere. The same goes for a second name, `const alias = slug`, and for one that is made of several results or has one inside it: `const [a, b] = await Promise.all([one(slug), two(n)])`, `let (a, b) = (one(slug), two(n))`, `const opts = { key: make(slug) }`. The last ones are common, also on the Function's own floor.

What would settle it: whether anyone misses it when walking through a loop, such as the one in `readR2` of #538 (APP-0034, part 3). If so, the Indexers give each step the names that it hands inward, beside `bound_to`, and each target of several the step that it comes from, since they know them already for the lines of use.

**Done by IDX-0009** (D-197): `const [a, b] = await Promise.all([one(slug), two(n)])` in TypeScript, where the names and the entries pair up one to one. All else here is still open.
