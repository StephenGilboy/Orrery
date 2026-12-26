### D-119 What counts as a step inside a Function [ENGINEERING 2026-12-26]

This is the rule that the gate of Zoom 1 is checked by: “Every step drawn is in the code and none is missing.” It reads the syntax and nothing else, so it knows no types. Where the syntax doesn't say, it draws a plain cube and never guesses a shape.

**Where to look.** The body of the Function, from top to bottom, in the order in which it runs: what a call is given comes before the call. A Function with a name of its own inside the body (D-77, D-83) has its own cube and is not entered. What stands inside the call of a Rust macro isn't seen.

**A chain** is a value and all that is called on it, such as `ctx.token_scopes.iter().filter(…).cloned().collect()`. Parentheses, `?`, `await`, `!`, `as` and `satisfies` don't end one. A chain is one step, but each filter, map or reduce in it is a step of its own.

**What is a step, and its symbol**

| Symbol | In Rust | In TypeScript |
| --- | --- | --- |
| Diamond: decide | `if`, `if let`, `match`, `let … else`, and a chain ending in `?` that does nothing but `ok_or` or `ok_or_else` | `if`, `switch`, `? :`, a `catch`, and a statement `a && f()`, `a \|\| f()` or `a ?? f()` |
| Funnel: filter | `filter`, `filter_map`, `retain`, `skip`, `skip_while`, `take`, `take_while`, `step_by`, `dedup`, `dedup_by`, `dedup_by_key`, `partition` | `filter` |
| Hexagon: do the same to each | `map`, `flat_map`, `for_each`, `try_for_each`, and the loops `for`, `while`, `loop` | `map`, `flatMap`, `forEach`, and the loops `for`, `for … of`, `for … in`, `while`, `do` |
| Wedge: reduce | `fold`, `try_fold`, `reduce`, `sum`, `product`, `count`, `min`, `max`, `min_by`, `max_by`, `min_by_key`, `max_by_key`, `all`, `any`, `find`, `find_map`, `position`, `last` | `reduce`, `reduceRight`, `some`, `every`, `find`, `findIndex`, `findLast`, `findLastIndex`, `join` |
| Cube: do something to a value | Every other call that isn't left out below; an operator with two sides whose result is bound, given back or is all that a closure does, such as `now + 30`; an assignment to something that is there already; a macro that is a statement or a bound value | The same, with `new` as a call |

- *Rust's `filter`, `map` and the like count only on many things.* `Option` and `Result` have them too. So the chain must also have one of `iter`, `iter_mut`, `into_iter`, `keys`, `values`, `values_mut`, `into_keys`, `into_values`, `chars`, `char_indices`, `bytes`, `lines`, `drain`, `windows`, `chunks`, `chunks_exact`, `split`, `split_whitespace`, `splitn`, `rsplit`, `split_terminator`, `zip`, `enumerate`, `rev`, `chain`, `cloned`, `copied`, `peekable`, `flatten`, `collect`, `sum`, `product`, `count`, `fold`, `try_fold`, `for_each`, `try_for_each`, `all`, `any`, `unzip`, `partition`, `max_by`, `min_by`, `max_by_key`, `min_by_key`, `position`, or start at a range. Without, the chain is a cube.
- *A decision has a way for each answer*: two for `if`, one for each arm of a `match` or `switch`, one for a `catch`. A way says whether it leaves the Function, the loop or the round. `else if` is a diamond on the way “no”.
- *The calls in a condition belong to its diamond*, and so do those in the value of a `match` or `switch`, the header of a loop and an operator's two sides. Only a funnel, hexagon or wedge in one stands before it as a step.
- *`?`* on a step marks it as one that may leave.
- *What a closure does lies inside the step that is given the closure*, and what a loop does inside its hexagon. A closure given to nothing is a cube with its steps inside, if it has any.

**What is left out**, and listed with its line, so that nothing is missing without a word:
- a chain that only reads: no call in it is given anything, such as `spec.name().motif()` or `now.get()`. It stays a step if it is a statement of its own, is awaited, or starts with a method of `self` or `this`, which is a Function of the same type;
- wrappers and what passes a value on: `Some`, `Ok`, `Err` and any other call in Rust whose last name starts with a capital, `Box::new`, `Rc::new`, `Arc::new`, `Vec::from`, `String::from`, `expect`, `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`, `ok_or`, `ok_or_else`, `map_err`, and `Promise.all`, `Promise.allSettled` and `Promise.resolve`;
- the `new` of a `throw`.

What only names, builds or gives back a value without a call or an operator is no step and isn't listed: a constant, a field, a literal, a struct, `return x`.

So each call in the body is in one place and one only: in a step, in the list, or in a Function of its own. The tests hold that for every input.

**What goes in and out.** Each parameter is a slanted sheet with its name and its type as written, `self` too. The type that comes out is one more, if it is written.

**What a step uses.** A line runs from each parameter and each step to every later step that names what it gave, by the scopes of the language. A call given straight to another is a line too. A value that is left out passes on what it was read from: `required` comes from `spec`.

**Names.** A cube is called by its calls, joined by ` · `, a diamond by its condition, a loop by its header, each as written in the code with runs of white space as one space. If its value is bound, that name is kept beside it. Nothing on the map is made up.

**`claims_for_routed` by this rule.** Before #565: a diamond `!ctx.token_scopes.allows(required)` with `missing_scope` on the way that leaves, the funnel `filter` that gives `scopes`, `checked_add · and_then` that gives `expires_at` and may leave, and `ScopeClaims::new`. After it, no funnel, and a cube `std::iter::once` before `ScopeClaims::new`. That is what was drawn by hand for D-80. Left out are `required_scope`, `name`, `motif`, `Err` and the `clone`s.

**What was tried.** A throwaway script ran this rule over all of Polyphony at bafd109, 5,189 Functions in Rust and 4,036 in TypeScript, and over the code files of #538.
- Half of the Functions have 3 steps or fewer, nine in ten at most 13 in Rust and 12 in TypeScript. The most is 255, `grantsPage`, with 139 at its first level; 99 in 100 have 22 or fewer there. 1 in 9 in Rust and 1 in 13 in TypeScript have none.
- Of 763 Rust chains with a `map`, `filter` or the like, 260 say nothing of many things. All 45 of those that were read work on an `Option` or a `Result`, so the cube is right.
- Of what reading chains leave out, nearly all are the likes of `as_str`, `to_string`, `clone` and `len`. A few do something: `next`, `shift`, `close`, `getReader`. Those are why the list is shown.
- The script lost about 3 calls in 100 to faults of its own, such as closures in a condition. The property above is there to catch that.

*Why:* D-80 has six symbols, and its gate asks that none is missing, so there has to be a line between what is a step and what isn't that a person can check with the code beside them. One step for each call would give `claims_for_routed` over twenty, and one for each statement would hide the funnel inside a chain and the Scope inside `ScopeClaims::new`.

**What it doesn't do.** D-80 has no symbol for a loop that isn't over a list, 82 of 1,700 here; it is a hexagon that says `while`. A `match` with five arms is one diamond with five ways. A loop that keeps only some things is a hexagon with a diamond in it, not a funnel. A project's own type with a method `map` gets a hexagon in TypeScript. What a call does isn't known before 1b.

*Way back:* The names are lists, one for each language, and nothing of this is stored (D-120). If Stephen's walk or the gate shows that a Function reads badly, the lists change and no File is parsed again.
