### D-179 Which jump a way says it takes [ENGINEERING 2026-12-28]

D-184 says that a way that leaves names what it leaves, and gives the words. This settles the cases that it leaves open, for Rust and TypeScript.

1. A jump that goes nowhere, such as a `break` without a loop, leaves nothing. No compiler takes such code.
2. A labelled block at the end of a way isn't looked into, in Rust as in TypeScript. A `break` anywhere in it can go on behind it, so `'a: { if d { break 'a; } return 1; }` doesn't always leave. Today Rust says that it does.
3. A `break` with the label of a `switch` or an `if` is `Block`: what has the label is left. That holds at the end of a `case` too, where one without a label says nothing (D-151, 16).
4. A `throw` in a closure is `Callback`, also if a `try` with a `catch` is around the closure. Who calls it isn't known.
5. A `finally` that leaves counts before the body of its `try`, since it runs last. So does one that ends its `case` with a `break`, and then the way doesn't leave. A `finally` around the decision isn't looked at: one that leaves takes the place of a `return` in its `try`, and the way still says `Call`. FU-0168 has that case.
6. A `?` anywhere in a step's own text counts, also in a closure without steps (amends D-131, 19). One in no step's text, as in `let y = x?;` or `unsafe { f(1) }?;`, still says nothing, since there is no step to say it at (D-131, 8 and 10). FU-0161 asks what the map should do there.
7. Rust's `try { … }` block isn't stable. A `?` in one counts as if the block weren't there, as today, which is wrong there (FU-0160).

It changes D-119, D-131 (19), D-151 (17) and D-184, which have a note that says so.

*Why:* The words are read as facts: “the call ends here” was wrong in `readR2`, and that is why D-184 has them. So where the syntax doesn't say that the code surely goes on somewhere else, nothing is said. A `?` is the other way round: its words are `can end`, so it counts wherever it stands.

*Way back:* It is decided in one function of `names.rs` and one of each language, and nothing of it is stored (D-120).
