---
id: FU-0124
picked_up_by: ""
status: "open"
---

IDX-0005 puts right what the TypeScript grammar misreads around `!`, type arguments and comparisons. No call is wrong in the Files of Polyphony and of 14 npm packages that were compared with TypeScript's own parser. In 76 of 36,000 generated lines one still is, and nobody writes such lines:

- a row of comparisons before an `&&` or `||`: `b < b.c < (c) || a > (d)`;
- a list with a comparison to `typeof b` or to a negative number beside one that starts with a call: `f(a < typeof b, g(1)!(c) > (d))`.

The last plan review found one more kind, `f(i < super.size, j > (m))`, in 70 of 20,000 lines of its own.

What settles it: a real File that has one. Until then more code would cost more than it gives.
