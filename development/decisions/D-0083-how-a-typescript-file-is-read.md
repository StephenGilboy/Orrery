### D-83 How a TypeScript File is read [ENGINEERING 2026-12-25]

**Names.** What has a name gives it to all that is in it, joined by `.`: a namespace or module, a class, an interface, a Function, a `const`, `let` or `var` with one name, a class field, a property of an object, and `export default`, which gives `default`. A call, an array, `declare global`, `export =` or a function without a name adds nothing, so `const app = create({ get() {} })` holds `app.get`. A key in quotes loses them, and a computed one stays as written, such as `[Symbol.iterator]`, without comments and spaces. Numbers for repeated names, bytes that aren't UTF-8 and the limit of 1,000 bytes are as in D-77. All names of a File together may have 10,000,000 bytes, without their numbers; once that is used up, each further Function is left out and counts as an error. This limit holds for Rust too. A number whose name is taken, because a method is called `"f#2"`, is passed over.

**What is a Function.** A function declaration with or without a body; a method of a class, an interface or an object; and a function or arrow function that is the value of a `const`, `let`, `var`, class field, property or `export default`, also inside parentheses, `as`, `satisfies`, `!` or `<T>`. One that is bound like this goes by the name it is bound to, and so does a class: `const f = function g() {}` is `f`. One that is declared goes by its own: `export default function handler() {}` is `handler`. A function with a name of its own that is bound to nothing counts wherever it stands. No other does: a callback, or `a.b = () => {}`, stays with what is around it. No Function here is a test.

**What belongs to a Function.** It starts at its first decorator or at its statement, with `export` and `const`; one that is bound to nothing starts at its own first word. The signature runs to the line of the brace, or of the arrow if the body has no brace, and the rest is the body. If that is the last line, there is no body. A Function that has a body and is on one line is all body. The doc comment is the nearest block that starts with `/**`. An empty line or another comment directly under it cuts it off; further down, below a decorator, neither matters. A block that starts on the line where the thing before it ends belongs to that: a statement, a member, a property, an argument of a call or the left side of an assignment. A comment behind the last brace is not in the Function, except behind a value of `export default` in parentheses or with `as T`, `satisfies T`, `!` or `<T>`.

**The grammar** is the official one, `tree-sitter-typescript`, whose newest version is of November 2024. It doesn't know `interface A<out T>`, `import("x").B<T>`, `typeof import("x")` as a type argument, or `export type * from`. Of 30,196 published Files from 97 packages 2,939 show an error for such reasons, most of them `.d.ts`, though nearly all are sound to TypeScript itself, and of Polyphony's 1,101 Files 5, all tests. Some things it reads as something else, without an error: `using a = ...` as an assignment, and an arrow function whose body is a tagged template with a type, such as ``(a) => sql<T>`…` ``, as a call of the arrow function. Neither gives a name. An `export` alone on its line it reads as a statement of its own, so the Function starts on the next line and a doc comment above the `export` stays with the File. A `let` alone on its line gives no name either, and a method below a `static` alone on its line starts without it.

**The limit** on what errors cost (D-77) is 100 million here. At Rust's 50 million three published Files are given up, which cost up to 78.6 million and take 16 MB. At 100 million none is. With all names of a File limited, a long name for 390,000 methods takes 274 MB; without, it took 1.8 GB. One line over and over is given up from about 67,000 bytes with `declare const a: import("x").B<string>;`, 91,000 with `interface Cell<out A> { a: A }` and 129,000 with `export type * from "./x";`.

**What no limit here stops.** A short File made for it can end the app, with or without errors in its text. The most found so far is over 6 GB, from 28 KB of TypeScript and from 35 KB of Rust. That is no maximum: no limit here holds for every File.

| Text | Size | Errors | MB |
| --- | --- | --- | --- |
| TypeScript, `a<b\|` 7,000 times, then `b` | 28.0 KB | 0 | 4,035 |
| the same, 7,100 times | 28.4 KB | | ended at 6,000 |
| Rust, `+return ->` 3,000 times | 30 KB | 3,000 | 3,853 |
| the same, 3,500 times | 35 KB | | ended at 6,000 |

The tests had a cap of 6 GB, so what these take without it isn't known. The Rust texts found all have errors. The parser takes the memory in one step at the end of the File, which can't be called off. D-77 called 1,037 MB the most and is corrected. A guard that counted how many ways of reading a text were open was tried: it let through the 28.4 KB above, gave up harmless tables of comparisons, and was dropped.

The app ends again each time that Pull request is opened. The Orchestrator accepts that on 2026-12-25 for slice 1a only, in both languages: Orrery then opens Stephen's own Repositories, nothing leaves the machine, and no published File tried is given up. It ends when Orrery is to open Pull requests from people Stephen doesn't know. What would hold is a parser in a process of its own (FU-0029), and that comes first then.

Adds to D-12, D-45, D-47, D-66 and D-77.

*Why:* A Worker's entry is `export default { async fetch() {} }`, so the story's five sorts of Function are not enough. Passing a name through a call keeps apart what would otherwise all be `get`. A newer grammar is a fork that is six weeks old, with one maintainer: not worth it for five test Files. `oxc` and `swc` know the whole language, but each would be a second kind of parser with guards of its own.

The names of one File have 185,496 bytes at most among the published ones tried.

*Way back:* Raise the version in the two tags, and every File is parsed again. FU-0038 says when to look for another grammar.
