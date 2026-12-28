---
id: IDX-0007
context: index
epic: IDX
title: What each step uses, in TypeScript
type: shell
wave: 20
branch: story/IDX-0007-what-a-step-uses-in-typescript
model_tier: mid
paths:
  - "crates/index/src/inside/**"
  - crates/index/tests/inside_typescript.rs
depends_on: [IDX-0005, IDX-0006]
decisions: [D-12, D-66, D-80, D-119, D-120, D-151, D-172, D-173]
blocked_by_oq: []
acceptance:
  - "In refill of #538 safetyFacts uses db and now, the first diamond uses safetyFacts, the filter uses safetyFacts and the first new Set, and record uses env, log and the filter"
  - "const and let mean something only in their block, var and a parameter in the whole Function, and a nearer binding hides a farther one"
  - "Each name in a pattern such as { value, ...rest } or [a, b] leads to the step that gave the value, also with a new name or a default"
  - "A name that is assigned again leads to that step below it, and behind an if without an else to the one before as well"
  - "The name in a catch leads to nothing, and the variable of a for … of and the parameter of a callback lead to the step they are inside of"
  - "A name that isn't bound in the Function gives no line, and a key of an object literal is no name, but { a } is"
  - "In any generated body, no step uses itself or a later one"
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
