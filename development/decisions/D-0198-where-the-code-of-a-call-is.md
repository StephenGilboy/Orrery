### D-198 Where the code of a call is [ENGINEERING 2026-12-29]

D-186 gives calls words and colours by where the called code is. This says exactly when the names in a File settle that. An answer is only given where it is certain; all else is “not known”. The Indexer gives it as `called` of a step.

**Which steps have an answer.** A cube to which a call belongs. With several calls, or if it is an operator or an assignment and a call belongs to it, it isn't known. A call that no step has, as in `x += v.len()`, gives no answer. A cube without a call, a decision, a loop and a list call have none at all.

| The call | Answer |
| --- | --- |
| A bare name that this Function binds exactly once, in a statement, to a closure or an inner Function that nothing can put another one in place of, and the call stands where that name is bound | in this Function |
| A bare name that nothing in this Function or around it binds, and for which the module has exactly one thing, a Function with a body | in this File, with the name of that Function |
| A bare name that nothing in this Function or around it binds, and that the module has only from `use` or `import`. Also a path in Rust that starts with such a name, a `new A()` in TypeScript, and in Rust a path that starts with `crate` | imported |
| All else, such as a method, `self.x()`, `this.x()`, `Self::x()`, `super::x()`, `::a::b()`, `Kinds.of()` | not known |

1. **In this Function** is all that stands in it, closures too, but not what stands in an inner Function, whose own name counts. What this Function takes counts, and its own name if it is an expression. A name bound anywhere in it is never one of the File's, wherever the call stands, so nobody has to know which of two things a name means at a place.
2. **Nothing can put another one in its place:** `const f = () => …` and `function f() {…}` in TypeScript; `fn f`, and `let f = |…| …` without a written Type, in Rust. Such a name is bound in all of its block, and one of `let` from behind it on. The own name of an expression, as in `[function g() {…}]`, isn't bound in a statement. In TypeScript a cast lets an assignment through, as in `(f as any) = other`, so a name that anything in the File gives a value to isn't known, by `=`, `&&=`, `++` or a loop.
3. **Around it** is everything that the Function stands in and that binds a name, up to its module: a Function, a closure, a block, a class with its own name, the header of a loop, a `catch`, a `match` arm, another case of the same `switch`, a `var` anywhere in a Function around it, and the Types that an `impl` or a `trait` takes.
4. **The module** is the nearest `mod` or namespace, or else the File. Not known is a name that it has twice, overloads in TypeScript, a Function without a body, and whatever isn't a Function, but for a `const` with one written there. `export { get } from "./a"` binds nothing. A name from `import type`, or with `type` before it in the list, isn't known: a call goes past it to a global of that name, such as `Response`.
5. **Every kind of name counts alike**, a `mod` and a Type like a Function. In Rust `a::b()` can lead to `mod a` beside a Function `a` that is imported.
6. **Names that nobody can see.** With `use x::*` in the Function or around it only `crate::…` is known. One at the top of the module changes nothing, since what is written there goes before it. But an `fn` or a `let` behind `#[cfg(…)]` may not be there, so it isn't known. The same goes for any `#![…]` inside a Function, and for every attribute before it but those of Rust that leave it as it is, such as `#[inline]`, `#[must_use]` and `#[allow(…)]`: `cfg_attr` can hold a `cfg`, `#[test]` is one, and a macro can put anything in its place. Nor is a name that can be written in two ways: with a letter beyond ASCII in Rust, or with `\` in TypeScript. `r#x` is `x`.
7. **With an error of the parser anywhere in the File** only “in this Function” is said, so `crate::…` isn't known then either.

**Where it can be wrong.** What a macro binds isn't seen, since macros aren't taken apart (D-119): an `fn` that it makes, or a name that it is handed, as in `bind!(get); get()`. An attribute that is a macro, on something else in the File, can bind a name in the same way. Two tests hold that. TypeScript is read as strict code, which every module is. In an old script that isn't, a `function` in a block of the File takes the place of one outside it with the same name. An `import` without the word `type` can bring in only a Type all the same, and the File doesn't show it; TypeScript refuses that with `isolatedModules`. A Function can also get another value as a member of something: what a namespace exports, as in `(A as any).get = other`, inside it too, and what an old script has, as in `(globalThis as any).get = other`.

**Two Commits.** Each has its own answer, and two steps can be the same though the answers differ. A Function that moved keeps its code while what it calls becomes an import. A new line among the imports would otherwise change every step that uses it.

**What the core checks.** Only a cube with a call has an answer, and with several calls it is “not known”. A cube with a call and without an answer is let through, as in a Function that no Indexer has read.

**What is kept.** The estimate of D-171 counts 3,100 bytes for a step in place of 2,050: 24 for the answer and up to 1,000 for a name, which is the longest that an Indexer gives.

It makes the table of D-186 exact, and amends D-171 in one number.

*Why:* A wrong colour would send a reader to the wrong place and cost the trust in all the others. The rule was tried on all of Polyphony at 7e6f9521 before it was built: TypeScript's own compiler was asked about 10,172 answers in 6,900 Functions, and none was wrong. To follow scopes, so that a name bound elsewhere in the Function stays known where that doesn't reach, would have won 131 answers more, and each mistake in a scope would be a wrong one.

*Way back:* The Indexer says “not known” for all. Nothing of it is stored (D-120).

**Amended by D-213** (2026-12-30): in Rust a `use …::*` at the top of a module is read. A name that the module has only from a `use` isn't always “imported” any more, and one that it doesn't have can be “in this File” or “imported” (6 and the table). A name that a Function around binds can be “in this File” (3). Each call has an answer of its own.
