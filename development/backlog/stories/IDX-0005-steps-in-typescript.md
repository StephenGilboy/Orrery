---
id: IDX-0005
context: index
epic: IDX
title: The steps inside a TypeScript Function
status: done
type: shell
wave: 18
branch: story/IDX-0005-steps-in-typescript
model_tier: mid
paths:
  - "crates/index/src/inside/**"
  - "crates/index/src/functions/**"
  - crates/index/src/lib.rs
  - crates/index/tests/inside_typescript.rs
depends_on: [IDX-0004, IDX-0003]
decisions: [D-03, D-12, D-66, D-75, D-80, D-83, D-119, D-120, D-121, D-125, D-131, D-151]
blocked_by_oq: []
acceptance:
  - "refill of Polyphony's safety log, its text written in the test as it is at #538, gives: safetyFacts, a diamond that leaves, new Set, map, new Set, a hexagon for the kinds with a do loop in it that holds a diamond, list, a hexagon with add in it and a diamond bound to cursor, then a diamond for the catch, filter and record"
  - "Each row of D-119's table for TypeScript gives its symbol: every name in it once, else if, switch with a default, a conditional expression as an argument, catch with and without a name, a statement a && f(), and each kind of loop with its steps inside; a call on a name in capitals, such as KEYS.map(f), is a list call; two cases that share their statements are one way; a break that ends a case doesn't leave"
  - "Promise.all(xs.map(f)) is one hexagon, awaited or not; Object.keys(x) and JSON.stringify(x) are cubes; new Map() is a cube, and the new Error() of a throw is left out and listed; the same body with comments, other line breaks and trailing commas gives equal names and own texts"
  - "A chain that only reads is left out and listed; one that is awaited, one that is a statement and this.close() are steps"
  - "An arrow function without braces gives the steps of its value, and a const that holds an arrow function is a Function of its own and isn't entered; what goes in keeps its type as written, also for a pattern such as { a, b }: T, and one with no type has none; this goes in if the body names it; a call in the default of a parameter is on the list; await db.first<T>(a) is a step first, and open && ws!.close(); a diamond open with a step close"
  - "Files ending in .ts, .tsx, .mts and .cts open, and any other gives NotUnderstood"
  - "In any generated body, and in every TypeScript text in the tests of IDX-0003, each call that isn't in a Function of its own, a Type or the computed name of a method is in one step or in the list, and in one only"
  - "A method declared without a body gives NoBody, a name that isn't there NoSuchFunction, a body with a syntax error NotUnderstood, 2,001 steps TooManySteps and 33 levels TooDeep; an if on nothing but a list call has the own text … and the lines of its condition; a call of something that isn't a name is in a step by the name D-125 gives it"
security:
  - "Given a File of any bytes and any name, when a Function in it is opened, then nothing panics and nothing is run; running out of memory is not covered (D-83)"
  - "Given closures, calls, chains or JSX nested 100,000 deep, when the Function is opened on a usual thread, then an answer comes back"
  - "Given the costly texts in the tests of IDX-0003, when a Function in them is opened, then they are given up as they are there"
tasks:
  - "Chains, and what is left out"
  - "Decisions, loops and callbacks"
  - "Limits and broken input"
---

## Intent
A TypeScript Function opens into its steps by the same rule as a Rust one, so that going from one language to the other on the map changes nothing about how it reads.

## Interface
Implements CORE-0010's `Opener` for the Files that `TypeScriptIndexer` takes. What IDX-0004 built for both languages is used, not copied.

## Notes
Which endings count is what `TypeScriptIndexer` has; if the acceptance line on endings names another set, the Indexer is right. The tries for D-119 are where IDX-0004 says. Run it on all of Polyphony as IDX-0004 does, and look at `grantsPage` in Fermata, the largest there is. At trust boundary B2.

## Out of scope
What each step uses (IDX-0007). JavaScript Files, which no Indexer reads.
