---
id: FU-0038
picked_up_by: ""
status: "open"
---

The official grammar for TypeScript, `tree-sitter-typescript` 0.23.2 of November 2024, doesn't know some newer syntax (IDX-0003, D-83): `interface A<out T>`, `import("x").B<T>`, `typeof import("x")` as a type argument, and `export type * from`. A File with it has errors though it is sound, may miss Functions near them, and a long one full of it is given up. Plain code can have it too: `f(a < -1, b > x)` is an error for the grammar, and so are a value called `using` and the loop `for (using x of xs)`. Some things it reads wrongly without an error. In `using a = f(), b = g()` only `a` is a binding for it, so a `b = c` there looks like an assignment (IDX-0005). Three give no name: `using a = ...`, an arrow function such as ``(a) => sql<T>`…` ``, and a `let` alone on its line. A `static` or an `export` alone on its line makes the Function start one line late.

It waits because Polyphony has it in 5 of 1,101 Files, all tests. Look at the grammar again when the official one has a new release, or when a Repository that Stephen opens shows many of these errors. What would settle it: the newer version, with the version in both tags raised. A fork, `tree-sitter-typescript-next`, says it knows the syntax. It was new and little used in December 2026, and nobody here has tried it.
