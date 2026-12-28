---
id: FU-0124
picked_up_by: ""
status: "open"
---

IDX-0005 puts right what the TypeScript grammar misreads around `!`, type arguments and comparisons. No call is wrong in the Files of Polyphony and of 14 npm packages that were compared with TypeScript's own parser. In 12 of 36,000 generated lines one still is, and nobody writes such lines: a row of comparisons with another one behind an `&&` or `||` and an operator after that, such as `b < b.c < (c) && a > (d) - await e`. Two forms of types do it too, and no compared File has them: in `new K<import("m").A<B>>(a)` the `import` counts as a call and the `new K` gives no value a name, and in `f<<T>(a: T) => T>(a)` the call `f` is lost.

What settles it: a real File that has one. Until then more code would cost more than it gives.
