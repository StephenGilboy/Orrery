---
id: IDX-0006
context: index
epic: IDX
title: What each step uses, in Rust
status: done
type: shell
wave: 19
branch: story/IDX-0006-what-a-step-uses-in-rust
model_tier: mid
paths:
  - "crates/index/src/inside/**"
  - crates/index/tests/inside_rust.rs
  - crates/core/src/inside/mod.rs
  - crates/core/src/inside/check.rs
  - crates/core/src/inside/error.rs
  - crates/core/src/inside/opener.rs
  - crates/core/src/inside/step.rs
  - crates/core/tests/inside.rs
  - "crates/service/src/api/inside/**"
  - crates/service/tests/inside.rs
depends_on: [IDX-0005]
decisions: [D-12, D-66, D-80, D-119, D-120, D-125, D-131, D-171, D-172, D-173]
blocked_by_oq: []
acceptance:
  - "In claims_for_routed at the head of #565 the diamond uses ctx and spec, missing_scope uses spec, expires_at uses now, once uses spec, and ScopeClaims::new uses ctx, spec, now, expires_at and once; at the base the filter uses ctx and spec, the cube inside it uses the filter and spec, and ScopeClaims::new uses ctx, spec, now, the filter and expires_at"
  - "A name bound twice in one block means the nearer one above; one bound inside a block, a closure or an arm of a match means nothing outside it"
  - "Each name in the pattern of a let, such as (motif, spec) or Some(x), leads to the step that gave the value; one in a match arm, an if let or a while let leads to that diamond or loop, and in a list call of a guard to what the value was read from; the variable of a for and the parameter of a closure lead to the step they are inside of, and the loop uses what it goes through"
  - "In Some(s) if allowed.contains(s) => g(s) the diamond uses allowed and not itself, and g uses the diamond"
  - "A name that is assigned again leads to that step below it; after let mut x = f(); if c { x = g(); } it leads to f and g, and with an else that assigns it too, to g and that one alone; a way that leaves the Function gives it nothing, and what a break has is there behind the loop"
  - "A value that is left out passes on what it was read from, through any number of them"
  - "A name that isn't bound in the Function, such as a constant or a Function, gives no line, and neither does a name inside a macro"
  - "In any generated body, no step uses itself or a later one"
  - "A Function with more than 100,000 lines of what is used in one Commit isn't opened, and says so; one with 100,000 is"
  - "A TypeScript Function has no lines until IDX-0007"
security:
  - "Given a File made so that its steps use hundreds of thousands of values, or so that finding them takes far more moves than the File has bytes, when a Function in it is opened, then an answer comes back within ten seconds and it holds no more than 100,000 lines for each Commit"
  - "Given closures and scopes 100,000 deep, and patterns with 100,000 names, when the Function is opened on a usual thread, then an answer comes back"
  - "Given 100,000 ways that all leave a loop, behind 50,000 names that were assigned, when the Function is opened, then an answer comes back within ten seconds"
tasks:
  - "Scopes and patterns"
  - "Values that are left out, and assignments"
---

## Intent
The map can draw where each value comes from and where it goes, so the flow of data is visible and not only the order of the steps.

## Interface
Fills `uses` in CORE-0010's step. Beside it there is one more reason in `NotOpened`, `TooMuchUsed` (D-173).

## Notes
In a loop a value can come from the round before. No line is drawn for that: a step only uses what stands above it. A diamond uses what its guards name, but not what only stands in its ways.

## Out of scope
Types, and anything that needs them, such as which field of a struct a value ends up in.
