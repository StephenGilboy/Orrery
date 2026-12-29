### D-119 What counts as a step inside a Function [ENGINEERING 2026-12-26]

This is the rule that the gate of Zoom 1 is checked by: “Every step drawn is in the code and none is missing.” It reads the syntax and nothing else, so it knows no types. Where the syntax doesn't say, it draws a plain cube and never guesses a shape.

**Where to look.** The body of the Function, in the order in which it runs: what a call is given comes before the call. A Function with a name of its own inside the body (D-77, D-83) has its own cube and is not entered. What stands inside the call of a Rust macro isn't seen. A block, `unsafe`, `async` or not, is read as if its braces weren't there, and so are `try` and `finally`.

**Symbols**

| Symbol | In Rust | In TypeScript |
| --- | --- | --- |
| Diamond: decide | `if`, `if let`, `match`, `let … else`, and `ok_or` before a `?` (see Chains) | `if`, `switch`, `? :`, a `catch`, and a statement `a && b`, `a \|\| b` or `a ?? b` |
| Funnel: filter | `filter`, `filter_map`, `retain`, `skip`, `skip_while`, `take`, `take_while`, `step_by`, `dedup`, `dedup_by`, `dedup_by_key`, `partition` | `filter` |
| Hexagon: do the same to each | `map`, `flat_map`, `for_each`, `try_for_each`, and the loops `for`, `while`, `loop` | `map`, `flatMap`, `forEach`, and the loops `for`, `for … of`, `for … in`, `while`, `do` |
| Wedge: reduce | `fold`, `try_fold`, `reduce`, `sum`, `product`, `count`, `min`, `max`, `min_by`, `max_by`, `min_by_key`, `max_by_key`, `all`, `any`, `find`, `find_map`, `position`, `last` | `reduce`, `reduceRight`, `some`, `every`, `find`, `findIndex`, `findLast`, `findLastIndex`, `join` |
| Cube: do something to a value | Calls (see Chains), operators, assignments and macros | The same |

*Rust's names in the middle rows count only on many things*, since `Option` and `Result` have some of them too; `retain`, `dedup`, `dedup_by` and `dedup_by_key` always count. For the others the chain must also have one of `iter`, `iter_mut`, `into_iter`, `keys`, `values`, `values_mut`, `into_keys`, `into_values`, `chars`, `char_indices`, `bytes`, `lines`, `drain`, `windows`, `chunks`, `chunks_exact`, `split`, `split_whitespace`, `splitn`, `rsplit`, `split_terminator`, `zip`, `enumerate`, `rev`, `chain`, `cloned`, `copied`, `peekable`, `flatten`, `collect`, `sum`, `product`, `count`, `fold`, `try_fold`, `for_each`, `try_for_each`, `all`, `any`, `unzip`, `partition`, `max_by`, `min_by`, `max_by_key`, `min_by_key`, `position`, or start at a range. Without, they are working calls.

**Chains.** A chain is a value and all that is called on it, such as `ctx.token_scopes.iter().filter(…).cloned().collect()`. Fields, indexes, parentheses, `&`, `*`, `!`, `-`, `?`, `await`, `as` and `satisfies` don't end one. It may start with a free call: a call of a name or path, `new X(…)`, or in TypeScript a call on a bare name with a capital, such as `Object.keys(…)`. Each call in it is one of four:
1. a *list call*: a name from the three middle rows;
2. a *wrapper*: a free call in Rust whose last name starts with a capital, such as `Some`, `Err` or an enum's variant; `Box::new`, `Rc::new`, `Arc::new`, `Vec::from`, `String::from`, `Promise.all`, `Promise.allSettled`, `Promise.resolve`; and called on a value, `expect`, `unwrap_or`, `unwrap_or_else`, `unwrap_or_default`, `ok_or`, `ok_or_else`, `map_err`, `zip`, `enumerate`, `chain`. One that is given a closure with a step in it is a working call, but for `ok_or` and `ok_or_else` in a chain that ends in `?`;
3. a *reading call*: one on a value that is given nothing, such as `clone()` or `iter()`;
4. a *working call*: any other, so every other free call, also one that is given nothing.

The chain is cut before and after each list call. Each list call is a step. Between the cuts, each run with a working call in it is one cube. The calls of a run without one belong to the list call after it, or to the one before if there is none after.

A chain without a list call or a working call is no step, but for two cases, of which the first that fits counts:
- it ends in `?` and has `ok_or` or `ok_or_else`: a diamond;
- it doesn't start with a wrapper, and it is awaited, or is a statement that ends in `;` (in TypeScript any expression statement), or its first call is on `self` or `this` itself, which is a Function of the same type: a cube.

In any other its calls are *left out*: they are listed with their place, so that nothing is missing without a word. So `await Promise.all(xs.map(f))` is one hexagon, and `Promise.all` is on the list. The `new` of a `throw` is left out too.

**Decisions**

| Code | Name of the diamond | Its ways |
| --- | --- | --- |
| `if`, `if let`, `? :` | the condition | `yes` and `no`, always both; `else if` is a diamond on `no` |
| `match`, `switch` | the value | one for each arm, by its pattern with its guard, or `default` |
| `let … else` | the pattern | `else`; the value comes before, as in any `let` |
| `ok_or`, `ok_or_else` before a `?` | the chain up to there | `none`, with the steps of the closure |
| `catch` | `try` | `catch` |
| the statements `a && b`, `a \|\| b`, `a ?? b` | `a` | `yes`, `no`, `missing`, in that order for the three |

A `match` or `switch` without arms is no diamond; its value is read like any other. With `let … else`, the pattern is the name that is kept beside the step that gives the value.

A way can have no steps. It says whether it leaves: whether it ends in `return`, `throw`, `break` or `continue`, or in a `?` diamond's case always.

**What belongs to a step that isn't a chain.** The calls in the guards of a `match` and behind `case` are treated like those in the diamond's value; its name and own text are the value alone. The diamond uses what they name too, except what the pattern of that arm binds. The runs of calls in the condition or value of a diamond, in the header of a `while`, `do` or `for (;;)`, and in the two sides of an operator that is a step belong to that step and are no steps of their own. List calls in there stand before it as steps, and so do decisions. What a `for … in` or `for … of` goes through is not such a header: its steps stand before the loop.

**Operators, assignments and macros**
- The value of a way or a block counts as bound, assigned, given back or all that a closure does when that of the whole `match`, `switch`, `if`, `? :` or block is. This only decides what is a step: a name bound to a decision is kept beside its diamond and not beside the steps in its ways, and a later use of the name leads to the diamond. A name bound to a block is bound to what the block ends in, as if the braces weren't there.
- An operator with two sides is a cube if its value is bound, assigned, given back, or all that a closure does, such as `now + 30`. Anywhere else, such as in what a call is given, it is as if it weren't there, and the calls in it are steps like any other.
- An assignment to something that is there already is a cube, named by its left side and its sign, unless its right side is a step: then that step is bound to the left side. `i += 1` in the header of a loop is part of the header.
- A macro in Rust is a cube if it is a statement, bound, assigned, given back or all that a closure does. Otherwise it is part of what it stands in.

**Closures and loops.** The steps of a closure lie inside the step that the call it is given to belongs to, also if that is a diamond. A closure given to nothing is a cube called `closure`, if it has steps. What a loop does lies inside its hexagon.

What only names, builds or gives back a value without a call or an operator is no step and isn't listed: a constant, a field, a literal, a struct, `return x`. So **each call in the body is in one place and one only**: it belongs to a step, or is left out, or stands in a macro or in a Function of its own. The tests hold that for every input.

**Names.** A chain's cube is called by its working calls, joined by ` · `, or by its last call if it has none. A free call goes by its path as written without type arguments, such as `std::iter::once`, `Object.keys` or `new Set`; one on a value by its own name alone, such as `route`. A list call goes by its name, a loop by its word and header, a macro by its name with `!`, any other step as the tables say or as written. Text from the code is without comments and has one space for each run of white space. If the value is bound, that name is kept beside the step's. Nothing on the map is made up.

**The own text** of a step is what two Commits are compared by (D-121): the tokens of its code, with one space between any two, without comments and without a comma before a closing bracket. In place of a step that stands before it or inside it is a `…`. For a diamond that is the condition, value or pattern, and for a loop its header; their ways and insides are not in it.

**What goes in and out.** Each parameter is a slanted sheet with its name and its type as written, `self` too, and `this` in TypeScript if the body names it. The type that comes out is one more, if it is written.

**What a step uses.** A step uses each parameter and each earlier step that gave a value named in its code, by the scopes of the language. Its closures count as its code; the ways of a diamond, but for the guards and `case`s above, and what a loop does don't, since the steps in there have lines of their own. A step that is given to it is used too. The parameter of a closure and the variable of a `for` lead to the step they are inside of. A name that the pattern of a `match` arm, an `if let` or a `while let` binds leads to that diamond or loop from the steps inside it; the diamond or loop doesn't use it itself, and in a step that stands before it, such as a list call in a guard, the name leads to what the value was read from. A value that is left out passes on what it was read from: `required` comes from `spec`. A name that is assigned more than once leads to every step above that may have given the value it has there. Rounds of a loop are not followed, so nothing leads to a later step.

**`claims_for_routed` by this rule.** Before #565, with its 21 calls:

| Step | Name | Bound to | Its calls |
| --- | --- | --- | --- |
| Diamond | `!ctx.token_scopes.allows(required)` | | `allows` |
| on `yes`, which leaves: cube | `missing_scope` | | `missing_scope` |
| Funnel | `filter` | `scopes` | `iter`, `filter`, `cloned`, `collect` |
| inside it: cube | `scope.motif() == audience` | | `motif` |
| Cube, may leave | `checked_add · and_then` | `expires_at` | `get`, `checked_add`, `ok_or`, `and_then` |
| Cube | `ScopeClaims::new` | | `new` |

Left out are `required_scope`, `Err`, `name`, `motif` and five `clone`. After #565 there is no funnel and nothing inside it, a cube `std::iter::once` with `once` and `collect` stands before `ScopeClaims::new`, and there are six `clone`. That is what was drawn by hand for D-80.

**What was tried.** A throwaway script ran this rule over all of Polyphony at bafd109, 5,189 Functions in Rust and 4,036 in TypeScript, and over the code files of #538.
- Half of the Functions have 3 steps or fewer, nine in ten at most 13 in Rust and 12 in TypeScript. The most is 255, `grantsPage`, with 139 at its first level; 99 in 100 have 22 or fewer there. 1 in 9 in Rust and 1 in 13 in TypeScript have none.
- Of 763 Rust chains with a `map`, `filter` or the like, 260 say nothing of many things. All 45 of those that were read work on an `Option` or a `Result`, so the cube is right.
- Of what reading chains leave out, nearly all are the likes of `as_str`, `to_string`, `clone` and `len`. A few do something: `next`, `shift`, `close`, `getReader`. Those are why the list is shown.
- The script lost about 3 calls in 100 to faults of its own, such as closures in a condition. The property above is there to catch that. The review of this decision then settled cases that the script had decided otherwise or not at all, so a builder's numbers can differ from these by some in a hundred.

*Why:* D-80 has six symbols, and its gate asks that none is missing, so there has to be a line between what is a step and what isn't that a person can check with the code beside them. One step for each call would give `claims_for_routed` over twenty, and one for each statement would hide the funnel inside a chain and the Scope inside `ScopeClaims::new`.

**What it doesn't do.** D-80 has no symbol for a loop that isn't over a list, 82 of 1,700 here; it is a hexagon that says `while`. A `match` with five arms is one diamond with five ways, where D-80 speaks of two. Both are on the list for Stephen. A loop that keeps only some things is a hexagon with a diamond in it, not a funnel. A project's own type with a method `map` gets a hexagon in TypeScript. A reading call at the end of a block, such as `None => self.x.clear()`, is left out, since nothing says whether its value is used. A long run of `else if` is one level deeper with each, and past 32 the Function isn't opened (D-120). A decision whose ways only give names, such as `if c { a } else { b }`, has no line from `a` or `b`. What a call does isn't known before 1b.

*Way back:* The names are lists, one for each language, and nothing of this is stored (D-120). If Stephen's walk or the gate shows that a Function reads badly, the lists change and no File is parsed again.

**Amended by D-131** (2026-12-26): one space for each run of white space, and a text as written, in “Names”; the comma before a closing bracket, in “The own text”; an assignment whose right side is a step, for `+=` and the like, in “Operators, assignments and macros”; and which runs of calls belong to a condition with a list call in it, in “What belongs to a step that isn't a chain”. It also settles what is left open here.

**Amended by D-151** (2026-12-27), for TypeScript only: which bare names with a capital make a call free, and what doesn't end a chain, in “Chains”; that an assignment is a cube, and its one name, in “Operators, assignments and macros”; the ways of a `switch`, when a way leaves, and what a `do` is called; and the calls in the computed name of a method, which are in no place.

**Amended by D-172** (2026-12-28): the cases that “What a step uses” leaves open, and that a value which only names pass on isn't followed when something inside it is changed.

**Amended by D-184** (2026-12-28): a way that leaves says what it leaves: the call, a callback, a loop, a round of it or a block.

**Amended by D-179** (2026-12-28): a way that ends in a labelled block doesn't leave, whatever the block ends in.

**Amended by D-197** (2026-12-29), for TypeScript only: names that take apart what `Promise.all` gives lead each to its own step, in “Operators, assignments and macros” and “What a step uses”.
