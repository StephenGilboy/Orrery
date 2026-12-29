### D-197 Names that take a `Promise.all` apart stand at their steps [ENGINEERING 2026-12-29]

By D-119 `Promise.all` is left out and what is in its list stands as steps. So in `const [a, b] = await Promise.all([f(1), g(1)])` no step gave the value of the whole, no step had a name, and `a` and `b` each led to both.

**When it holds.** In TypeScript, for a `const`, `let` or `var` with a value and for an assignment with `=` that is a statement, if

1. on the left stands a pattern in square brackets, with a place in it that isn't a gap, and without a rest;
2. on the right stands an `await` of a call of `Promise.all` or `Promise.allSettled`. Brackets, `as`, `satisfies`, `!`, `<T>` and more `await` may be around it, and nothing else;
3. nothing in the Function binds the name `Promise` there. A name from outside, such as an import, isn't seen, as none is (D-172);
4. the call is given one thing: a list that is written there, which may have the same around it but no `await`. It has no spread, and as many places as the pattern. A gap is a place; a comma at the end isn't one.

**Then** each place is a binding of its own, and the names get their values behind the whole list.

1. If a step gives the value of the entry, it is bound to what stands at that place in the pattern: a name, `{ a, b }`, or a member such as `o.x`; a default isn't named, so it is `a` for `a = 1`.
2. The names there lead to what the entry was read from: that step, or without one what the entry uses, or nothing for a gap in the list.
3. An assignment has no cube if a step gives the value for each place that isn't a gap. Otherwise the cube `[a, b] =` stays for the other places: it uses what their entries were read from, and their names lead to it. What a member in the pattern names gives no line (D-178, 2).

**What is a step doesn't change**, but for that cube. An entry is read as something that a call is given, so `now + 30` in the list is no step. If a closure with a step in it is given to `Promise.all`, the call is a step itself (D-119) and has the name of the whole, as before.

**All else is as before:** one name for the whole; a list that isn't written there or has another length; `Promise.race` and `Promise.any`; something behind the call, such as `.then(…)`; no `await`; the header of a `for`; an assignment that is a value or stands in a condition; and a list in the list, whose names all lead to each of its entries. The same in Rust, such as `tokio::join!`, waits for a rule of its own.

It changes these, and each has a note that says so: D-119, “A value that is left out passes on what it was read from” and that an assignment is a cube; D-172, 4 and 7; D-178, 4; and D-193, “Not lit”, 6, since the window lights a name that a step has.

*Why:* The line says that a value can come from there, and here the code says from which. In Polyphony at 7e6f9521 it holds for 8 of 6,902 Functions, all of them one to one, so that is all that is taken up (FU-0187). They are at the start of the Functions that check who the owner is, where a reader needs the names most.

*Way back:* `Grammar::side_by_side` gives nothing. Nothing of it is stored (D-120).
