### D-131 Cases that the rule for steps left open [ENGINEERING 2026-12-26]

D-119 says what counts as a step inside a Function, and D-125 how it is written down. This settles the cases that both leave open or that can be read in two ways. It holds for Rust and for TypeScript; where only one has the syntax, only that one is meant.

**Names**
1. One space for a run of white space or comments, but none after `(`, `[`, a `.` or the `<` of type arguments, and none before `)`, `]`, the `>` of type arguments, a `.` or a `,`. A comma before a closing bracket goes, also in own texts, but for that of a tuple of one, `(x,)`. In the call of a macro, where a tuple looks like anything else in brackets, that one goes too. String, character and template literals stay as they are, blanks too. So a formatter that breaks lines changes no name.
2. Rust's `mut` before a name that is bound is no part of the name, in what goes in, a `let`, a `for` or any pattern: `let mut x` binds `x`. It stays in own texts. `&mut` stays everywhere.
3. A macro keeps its path, `tracing::info!`. A call's path that is over 1,000 bytes long as written keeps its type arguments; without them it would need a text of its own, which takes memory by the square of how deep such paths nest.
4. `&mut self` goes in as `self`, with `&mut self` as its type. `self` alone has none, and so has `mut self`.

**Chains**
5. A list call is called on a value. A free call never is one, so `count(failed)` and `std::mem::take(x)` are working calls. Of the names that make a chain one over many things, only calls on a value count, also the list call itself, as in `rows.count()`. A free call does it too if its path has `iter` before its last name, as `std::iter::zip`.
6. “Ends in `?`”: no call comes after the last `?`. Such a diamond is called by the chain up to that `?` and without it; its own text is the whole chain, and it may leave. So `x.ok_or(E)?.id` is called `x.ok_or(E)`.
7. “Awaited”: there is an `await` anywhere in the chain. “Starts with a wrapper”: with a free one, so `x.expect("m");` is a cube. “On `self` itself”: with nothing between, not even a field or brackets.
8. What is awaited without any call, such as `fut.await?` or `await ready`, is no step, since nothing gives it a name.
9. A step's code ends with its last call and the `?` and `await` directly around that. The last step of a chain has all else around it that doesn't end a chain, such as `!`, `&` or `as u64`.
10. An operator, macro, decision or closure is looked through to in the same way: with only brackets, `&`, `*`, `!`, `-`, `?`, `await`, `as`, a field or an index around it, as in `(a + b)[i]`, it counts as bound, given back or a statement if the whole is. The name of an operator and the own text of an operator, macro or closure are then of the whole, so `(sum & 0xff) as u8`. What stands inside the brackets of an index, as in `v[a + b]`, is read like what a call is given: in a chain, or as a part of an operator, macro or closure, it stands before that step, and otherwise after the steps of the value that it is an index of. A decision's stay as D-119 has them, and a block has no step of its own. So what stands around one of these, such as the `?` in `unsafe { f(1) }?`, is in the own text of the step around it if there is one, and otherwise only in that of the body. No step in the block may leave by it. The own text of a step around a decision has one `…` for the whole of it, and for a `let … else` one for the pattern and one for the block behind `else`.

**In a condition**, and so in every place where D-119 gives runs of calls to a step: the value and guards of a `match`, `case`, the header of a `while`, `do` or `for (;;)`, and the sides of an operator.
11. Of a chain with a list call, a run with a working call belongs to the diamond, and so does its text. A run without one goes to a list call as everywhere. What the diamond's part and the list call's part cut off from each other is a `…`. `if load(a).iter().any(f)` is a wedge `any` with the own text `… . any ( f )` and the call `any`, and then a diamond with `load ( a ) . iter ( ) …` and the calls `load` and `iter`. The lines of a step don't count what such a `…` stands for. An index with no call between it and a list call behind it belongs to the list call, here as in any chain: `if rows(a)[idx(b)].count() > 0` is a cube `idx`, a wedge `count` with `… [ … ] . count ( )`, and then the diamond with `rows ( a ) … > 0` and the call `rows`.
12. The last list call there ends as any other step does, so `if !xs.iter().any(f)` has the own text `! …`.
13. What a list call there is given is read as if the condition weren't there. `if xs.iter().skip(first(n)).any(f)` is a cube `first`, a funnel, a wedge and then the diamond. Which runs work is decided for this by the names alone, before any closure is read.
14. A block there is read as if its braces weren't there: its statements stand before as steps, and what it ends in belongs to the condition.

**Statements and assignments**
15. A compound assignment, such as `total += f(x)`, is always a cube of its own, and nothing is bound to its left side, since what gives the right side didn't give the value. Its right side is read like what a call is given: `f` is a step before it, a decision too, an operator or macro is part of it, and in `at += part.len() + 1` `len` is left out. A plain `=` binds as D-119 says. The right side runs before the left.
16. A macro in a way is a cube if the whole decision is a statement, with or without `;`. One at the end of a loop's body always is. A chain that only reads needs a `;` of its own, as D-119 says of `None => self.x.clear()`.
17. The value of a `break` or `yield` counts as given back. In a condition, what is given back is a part of the condition, as in `b || return c + 1`.

**Closures, ways and loops**
18. A closure is given to the nearest call that has it in what it is given, also inside a struct, a tuple or an array, but not one in a way, a loop, another closure or a `let` in there. In `f(|x| move |y| g(y))` the second closure is given to nothing: a cube `closure` in `f`, with `g` in it. One that a method is called on, or that stands in an index, is given to nothing either, as in `f((|x| g(x)).boxed())`.
19. A step may leave if its own text has a `?` that isn't in a closure, an `async` block or a Function of its own in it. For a step inside a closure that means leaving the closure. In the same way a way that ends in an `async` block doesn't leave by a `return` in there. A way that ends in a decision doesn't leave, even if each of its ways does.
20. The header of a loop is what stands between its word and its body. So `loop` has an empty own text and the line of its word.
21. A range with two ends, `a..b`, is an operator with two sides.
22. A macro and a call belong to what is read; **calls in a Type, a pattern, an attribute or an item in the body**, such as `[u8; size()]`, a `const`, an `enum`'s value or a class's field, don't run with the Function. They are left out and listed. Functions in such an item are Functions of their own, as everywhere.

It changes these sentences of D-119, which has a note that says so:
- “one space for each run of white space” (1), and text “as written” where a `mut` goes (2);
- “without a comma before a closing bracket”, for a tuple of one (1);
- “its path as written without type arguments”, for a name over 1,000 bytes (3);
- “unless its right side is a step” (15);
- “The runs of calls in the condition or value of a diamond …”, as to which these are (11, 13).

*Why:* Two Indexers follow this rule, and where it left a choice each would have made its own. The cases come from reading Polyphony and the grammar before the first of them was built. Where there was more than one good answer, the one was taken by which a changed text shows in the step that has the changed call, and by which nothing is said of a value that isn't so.

*Way back:* Nothing of it is stored (D-120).

**Amended by D-151** (2026-12-27), for TypeScript only: the comma that stays in an array (1), `??=`, `||=` and `&&=` and the order of an assignment (15), which statements count as ended (16), the header of a `do` (20), and that a Type has no calls (22).

**Amended by D-179** (2026-12-28): a `?` anywhere in a step's own text counts, also in a closure or an `async` block in it, in 19.
