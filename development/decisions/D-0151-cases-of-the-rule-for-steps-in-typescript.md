### D-151 Cases of the rule for steps in TypeScript [ENGINEERING 2026-12-27]

D-119 says what counts as a step inside a Function, and D-131 settles what it left open, with Rust in hand. This settles what is different in TypeScript. D-131 holds but for what is said here.

**Chains**
1. A name without a small letter, such as `KEYS`, is a constant and so a value: `KEYS.map(f)` is a hexagon and `KEYS.values()` only reads. `JSON`, `URL` and `CSS` are not; calls on them, and on any other bare name with a capital, are free ones, called `JSON.stringify` or `Object.keys`. So `Kinds.map(f)` is a cube.
2. `new X(…)` is a free call by the name `new X`, without type arguments, and its place is that of `new`. `import(…)` and `super(…)` are free calls too. A tagged template, `` sql`…${x}` ``, is a call of its tag that is given something.
3. `super.close()` counts as `this.close()`. `?.` is a `.`, and `!`, `typeof`, `void`, `~` and `+` in front of a value don't end a chain. A `!` or type arguments around what is called change nothing about its name, and stay in the own text.
4. The names after “called on a value” in D-119's list of wrappers are Rust's. Of the free ones TypeScript has the three with `Promise`. A free call whose name has a capital, such as `Number(x)`, works.
5. Where the grammar misreads a `!`, type arguments, `` f<T>`x` `` or two comparisons, the steps are those of what TypeScript reads: `await db.first<T>(a)` is a call `first`, awaited; `a + b!.c(d)` an operator with `c` in it; `open && ws!.close();` a diamond `open` with `close` on `yes`; `delete a![b]` a cube called as written; `i < xs.length && c > (d)` an operator; and `` (r) => sql<T>`x` `` a closure with a call `sql`.
6. What is thrown is given back. If its chain starts with a `new`, that is a wrapper, so `throw new Limit(f(1))` is a cube `f`, and `new Limit` is left out. In `throw a ? new A() : new B()` that holds for each. In `throw a ?? new B()` the operator is a step, and `new B` is a part of it.

**Statements and assignments**
7. An expression statement counts as one that ends in `;`, whether it has one or not, and so does what a way ends in if the decision is such a statement. So `open && x.close();` has a cube `close` on `yes`.
8. `using x = f()` and `await using x = f()` are bindings. What is on the left of an assignment runs before what is on the right: in `a[f()] = g()` `f` comes first. An assignment has a value, that of the step which it is or which it gives its name to. A step can have several names, and they stand beside it as written, `a = b` for `a = b = f()` and `x = y` for `const x = (y = f())`. If they are over 1,000 bytes long together, only the first one does, since joining them takes a text of its own, as in D-131, 3. A closure that is assigned is given to nothing, as one in a `let` is by D-131, 18, also in what a call is given, but not where 12 makes the assignment a part of something. In a pattern on the left, D-131, 22 holds.
9. The right side of `??=`, `||=` and `&&=` may not run, so they are decisions: `x ??= f()` is a diamond `x` with the way `missing`, `no` or `yes`, on which `f` is bound to `x`. If the right side is no step, a cube `x ??=` stands there, with the sign and the right side as its own text. In `const y = (x ??= f())` the diamond is bound to `y`.
10. `i++`, `--i` and `delete a[b]` are assignments without a right side: a cube each, called as written, and `const id = n++` binds it to `id`.
11. In `a(), b` all but the last are statements, and the last is the value of the whole.
12. In a condition, and in every place that D-131, 11 means by that, an assignment, `i++`, a binding and `a, b` are parts of it, `??=`, `||=` and `&&=` too: `while ((m = next(s)) !== null)` is a loop with the call `next`, and nothing is bound beside it. In `for (a[f()] of xs)` the left side is left out as a pattern is, with its calls on the list. This holds for the whole header of a `for (;;)`. What a list call there is given or called on is read as if the condition weren't there (D-131, 13), so in `while ((xs = next()).filter(f).length)` a cube `next`, bound to `xs`, stands before the funnel and the loop.

**What goes in, and Types**
13. A parameter goes in by its name or pattern, `...rest` with its dots, without `?`, its default or words such as `readonly`. One called `this` is what goes in as `this`, once. A default may run or not, so its calls are left out and listed. Its text stands before that of the body in the own text of the whole Function, so no change of one goes unseen. Without defaults that is the text of the body.
14. A Type has no calls. `import("x").T` in one isn't listed. Decorators, classes, enums and namespaces in a body are items (D-131, 22), and a default in a pattern belongs to that. A call in the computed name of a method belongs to that method and isn't seen.

**Decisions and loops**
15. The brackets that belong to `if` or `switch` are no part of the condition; those of a loop are part of its header (D-131, 20).
16. A `case` without statements is one way with the next, by the names of both, `"a", "b"` or `"c", default`. One whose statements run on into the next has only its own. A `break` without a label that ends a `case` says where it ends and doesn't leave; anywhere else in it, it does.
17. The diamond of a `catch` has the word as its own text, and one way, `catch`. A way that ends in a `try` leaves if its `finally` does, or if its body does and it has no `catch`. A Function declared behind a `return` changes nothing about that.
18. A `do` is called `do … while (x)`, and its own text and lines are those of `(x)`. What it does is read before that, but a list call in `(x)` stands before the loop, as D-119 has it for each header.

**Names and texts**
19. `${` and `}` in a template have no space on their inner side. A text in JSX and the entities beside it, such as `&amp;`, are one. In it a run of white space at either end goes if it has a line break, and any other is one space. In an array a comma that follows a `[` or another comma stays, since it counts.

It changes these sentences, and D-119 and D-131 each get a note at their end that says so:
- D-119, “in TypeScript a call on a bare name with a capital” (1); “one for each arm” and “whether it ends in `return`, `throw`, `break` or `continue`” (16); “a loop by its word and header” (18); in “Operators, assignments and macros”, that an assignment is a cube (9), and its one name (8); “each call in the body is in one place and one only”, which a call in a computed name isn't (14); and the list of what doesn't end a chain, with `typeof`, `void`, `~` and `+` (3);
- D-131, 1 “A comma before a closing bracket goes” (19); 15, “A compound assignment […] is always a cube of its own” (9) and “The right side runs before the left” (8); 16, “A chain that only reads needs a `;` of its own” (7); 20, “what stands between its word and its body” (18); 22, “calls in a Type” (14).

*Why:* Rust's cases were settled with Rust in hand. These come from TypeScript's grammar and from Polyphony, with the counts in the plan of IDX-0005. Where there was a choice, the one was taken by which nothing is said that isn't so, such as a `case` that seems to do nothing.

*Way back:* Nothing of it is stored (D-120).

**Amended by D-179** (2026-12-28): a `finally` that ends its `case` with a `break` takes the place of what its `try` ends in, in 17.
