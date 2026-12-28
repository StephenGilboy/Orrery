---
id: IDX-0007
context: index
epic: IDX
title: What each step uses, in TypeScript
status: done
type: shell
wave: 20
branch: story/IDX-0007-what-a-step-uses-in-typescript
model_tier: mid
paths:
  - "crates/index/src/inside/**"
  - crates/index/tests/inside_typescript.rs
  - crates/index/tests/inside_rust.rs
depends_on: [IDX-0005, IDX-0006]
decisions: [D-12, D-66, D-80, D-119, D-120, D-131, D-151, D-172, D-173, D-178]
blocked_by_oq: []
acceptance:
  - "In refill of #538 safetyFacts uses db and now, the first diamond uses safetyFacts, the filter uses safetyFacts and the first new Set, and record uses env, log and the filter"
  - "const and let mean something only in their block, var and a parameter in the whole Function, and a nearer binding hides a farther one"
  - "Each name in a pattern such as { value, ...rest } or [a, b] leads to the step that gave the value, also with a new name or a default"
  - "A name that is assigned again leads to that step below it, and behind an if without an else to the one before as well"
  - "The name in a catch leads to nothing, and the variable of a for … of and the parameter of a callback lead to the step they are inside of"
  - "A name that isn't bound in the Function gives no line, and a key of an object literal is no name, but { a } is"
  - "In any generated body, no step uses itself or a later one"
  - "A name that is assigned in a condition leads to the step with that condition behind it, and in the rest of it to what the value was read from"
  - "Behind a switch without a default a name can have what it had before, and a case that runs on hands what it has to the next one"
  - "In a catch and a finally a name leads to what it had before the try and to each value it got in it, and behind them to what each way that goes on gave it"
  - "A break, a continue, a return and a throw take what a name has to where the code goes on, with a label too"
security:
  - "Given a File made so that finding what its steps use takes far more moves than the File has bytes, with names in many try blocks, cases that run on, labels or loops, when a Function in it is opened, then an answer comes back within ten seconds"
  - "Given names in closures, blocks, patterns and try blocks 100,000 deep, when the Function is opened on a usual thread, then an answer comes back"
tasks:
  - "Scopes, patterns and var"
  - "Values that are left out, and assignments"
---

## Intent
The flow of data is as visible in a TypeScript Function as in a Rust one.

## Interface
Fills `uses` in CORE-0010's step, with what IDX-0006 built for both languages.

## Notes
`this` is what goes in, as IDX-0005 has it.

## Out of scope
Types, and names that come from another File.
