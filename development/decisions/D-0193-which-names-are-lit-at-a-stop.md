### D-193 Which names are lit at a stop [ENGINEERING 2026-12-29]

While a value is followed, the names that count in the lit lines are lit more strongly (D-184). These are the names of what the step uses of the value and the one that it gives itself.

**From a pattern** such as `{ slug, version: v }` come the names that it binds:

- Outside brackets `=` parts two targets, and both count: `x = y`.
- A target with a `.` or an index, such as `o.p`, `xs[i]` or `xs![i]`, gives none (D-172, D-178), and neither does one behind a `*`.
- Inside brackets `=` begins a default, up to the next comma there: `{ a = f(x, y), b }` gives `a` and `b`.
- A word before `:`, `(`, `{` or `::`, or behind `::`, names a field or a type. A computed key, a text in quotes, a number, `mut`, `ref`, `box` and `_` name nothing.
- Inside brackets a word that begins with a capital is none, since in Rust it binds nothing. Alone it is one, for `const Page = …` in TypeScript.

**In a line** a name is lit where it stands as a whole word of letters, digits, `_` and `$`. Behind a single `.` or a `#` it is a field and isn't lit; behind `..` it is.

**Lit without need:** the word in a text or a comment on those lines, the key in `{ slug: x }`, and `number` in a default with two Types, `{ a = new Map<string, number>() }`.

**Not lit:**

1. What a loop hands to the steps in it, `r` in `for (const r of rows)`.
2. What a list call or another closure does, `z` in `.map((z) => …)`.
3. What a way does, `y` in `if let Some(y) = …`, also `m` in `if ((m = re.exec(slug)) !== null) { g(m); }`.
4. A second name for a value, as in `const alias = slug`.
5. A TypeScript name with a capital in a pattern, `{ Page }`.
6. A name for several results that are taken apart at once, or for something that a result is only a part of: `a` in `const [a, b] = await Promise.all([one(slug), two(n)])` or `let (a, b) = (one(slug), two(n))`, and `opts` in `const opts = { key: make(slug) }` or a struct. The steps give their results without a name there, so at `one` only `slug` is lit, and at a later `use(a)` nothing.

For the first three the list has only the step as the giver. Its own name is that of its result, which isn't there yet inside it, so it isn't lit there. The card says what is used in each case, in the sixth as `the result of one`. FU-0181 has what it would take to light them.

It adds to D-184.

*Why:* The names are found by their letters. The Indexers know which name stands where, but then each place would have to go through the comparison of two Commits with its step. The light is an aid for the eye and states nothing. A wrong name lit is worse than none, so what can't be told from the list stays dark.

*Way back:* One module in the Core. Without it the lines alone are lit.

**Amended by D-197** (2026-12-29): the steps in `const [a, b] = await Promise.all([one(slug), two(n)])` have their names now, in “Not lit”, 6. So `a` is lit at `use(a)`, and at `one` if it stands on the lines of that step. In a list with a line for each call the pattern stands further up, and there the card alone says `Gives a`. The rest of 6 stays.
