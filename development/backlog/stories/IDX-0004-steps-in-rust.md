---
id: IDX-0004
context: index
epic: IDX
title: The steps inside a Rust Function
status: done
type: shell
wave: 17
branch: story/IDX-0004-steps-in-rust
model_tier: mid
paths:
  - "crates/index/src/inside/**"
  - "crates/index/src/functions/**"
  - crates/index/src/lib.rs
  - crates/index/Cargo.toml
  - crates/index/tests/inside_rust.rs
depends_on: [CORE-0010, IDX-0001]
decisions: [D-03, D-12, D-66, D-75, D-77, D-80, D-83, D-119, D-120, D-121, D-125, D-131]
blocked_by_oq: []
acceptance:
  - "claims_for_routed, its text written in the test as it is at the base and at the head of #565, gives the steps, names, ways and left-out calls that D-119 lists for each, with ctx, spec and now going in and Result<ScopeClaims, CounterpointError> coming out"
  - "Each row of D-119's table for Rust gives its symbol: every name in it once, if let, let else, match with three arms, else if, a range as the source, and each kind of loop with its steps inside"
  - "Option and Result chains with map, filter and and_then are one cube, and the same names behind iter() are a funnel or a hexagon; load(a).iter().filter(f).map(g).collect() is a cube, a funnel and a hexagon"
  - "The calls in a condition, in the value of a match and on both sides of a bound operator belong to that step; so do the calls in a match guard; a filter in a condition or a guard stands before it; the step of a closure in a condition is inside the diamond, one of ok_or_else before ? on its way none, and one of map_err makes that chain a cube; in f(a + g(b)) g is a step of its own; an if on nothing but a list call has the own text … and the lines of its condition; a call of something that isn't a name, such as (self.f)(x), is in a step by the name D-125 gives it"
  - "spec.name().motif() is left out and listed; self.route(), self.flush(); as a statement, and one that is awaited are steps; Some, Err, Self and an enum's variant are left out, and what they are given is not; HashMap::new() is a cube"
  - "A Function inside another is not entered and opens by its own name, outer::inner; T::f#2 opens the second; a method declared without a body gives NoBody, a name that isn't there NoSuchFunction, and a body with a syntax error NotUnderstood; 2,001 steps give TooManySteps and 33 levels TooDeep; a path that doesn't end in .rs, and a File that is given up, give NotUnderstood"
  - "In any generated Rust body, and in every Function of this workspace, each call that isn't in a macro or in a Function of its own is in one step or in the list, and in one only; those in Types, patterns, attributes and items are in the list"
  - "The own text of ScopeClaims::new at the head of #565 is as D-119 has it, with … for the call of once; the same body formatted over other lines, with comments and with a comma at the end of each list gives equal names and texts"
security:
  - "Given a File of any bytes and any name, when a Function in it is opened, then nothing panics and nothing is run; running out of memory is not covered (D-83)"
  - "Given closures, blocks, calls or chains nested 100,000 deep, when the Function is opened on a usual thread, then an answer comes back"
  - "Given the costly broken texts in the tests of IDX-0001, when a Function in them is opened, then they are given up early as they are there"
tasks:
  - "Finding the Function by its name"
  - "Chains, and what is left out"
  - "Decisions, loops and closures"
  - "Limits and broken input"
---

## Intent
What a Rust Function does to its data can be read from its body, step by step, and nothing in it is left out without a word. It is what the gate of Zoom 1 checks by hand on `claims_for_routed`.

## Interface
Implements CORE-0010's `Opener` for `.rs` Files. The File is parsed as `RustIndexer` does it, with the same limits and the same names.

## Notes
- `/mnt/project-files/zoom-steps/` in the Claude project has the script the rule was tried with, `steps.py`, and what it gave for #565 and #538. It is a sketch with faults: it calls itself for each level, and it loses closures inside conditions. Don't port it.
- `functions/rust/walk.rs` never calls itself, however deep the tree is. This has to hold here too.
- Before asking for review, run it on every Function of a real clone of Polyphony at bafd109, outside CI, and put in the notes the numbers that D-119 has: how many steps, which symbols, what is left out. A number far from D-119's is a finding, in the code or in D-119.
- At trust boundary B2, as IDX-0001.

## Out of scope
What each step uses (IDX-0006). Going from a call into the Function it calls (Zoom 2).
