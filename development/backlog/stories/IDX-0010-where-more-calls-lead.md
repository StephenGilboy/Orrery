---
id: IDX-0010
context: index
epic: IDX
title: Where more calls lead
status: done
type: domain
wave: 30
branch: story/IDX-0010-where-more-calls-lead
model_tier: mid
paths:
  - "crates/index/src/inside/**"
  - "crates/index/tests/**"
  - "crates/core/src/inside/**"
  - "crates/core/tests/**"
  - "crates/service/src/api/inside/kept.rs"
  - "crates/service/src/api/inside/mod.rs"
  - "crates/service/tests/inside.rs"
  - "crates/app/tests/follow/cards.rs"
  - "crates/app/tests/zoom/calls.rs"
  - "crates/app/examples/zoom.rs"
depends_on: [IDX-0008, APP-0035]
decisions: [D-10, D-119, D-120, D-165, D-171, D-186, D-198, D-203, D-213]
blocked_by_oq: []
acceptance:
  - "In Rust a bare name that the module has only from use super::*, use helpers::* or use super::helpers::* is in this File, with the name of the Function, if the module around or the module helpers, written in this File, has one Function of that name that can be seen from there"
  - "A bare name that nothing in the File has, in a module with a use of everything from elsewhere, is imported; drop, size_of and the other names that Rust always has are not known"
  - "Not known: a name that two of those modules have, one that a macro beside the Function may have made, one behind a cfg that the Function isn't behind itself, one that the Function or anything around it binds to anything else"
  - "In both languages a name that a Function around this one binds once, to an inner Function or a const closure, is in this File with the name of that Function, if the File has a name for it and the call stands where it is bound; without a name it is not known"
  - "Every call of a Function has an answer of its own, also with others in one step, in an operator, a decision, a loop or a list call, and if it is left out; the answer of the step is as it was"
  - "Of the answers for all Functions of Polyphony none is wrong by rust-analyzer and by TypeScript's compiler; the share of steps not known in #710, #565 and #538 is at most 40% in Rust, where it was 50.7%, and 26% in TypeScript"
  - "Opening a Function takes at most a tenth longer than before on the largest Files of Polyphony, and each hostile File is opened within the 60 seconds that the hostile Functions of the Indexer's tests have"
tasks:
  - "What a module in Rust brings in without naming it"
  - "Functions that a Function around binds"
  - "An answer for each call"
---

## Intent
More of the calls in a Function say where their code is, above all those of a test to the helpers of its File. An answer is only given where it is certain: a wrong one is worse than none.

## Interface
`Call::called: Called`. `InnerStep::called` and its rule stay.

## Notes
- FU-0173 has the counts from which this came, and FU-0190 the second line of tasks.
- What the card and the map say of several calls is APP-0038.
- The files in `crates/service` and `crates/app` only get the lines without which they don't compile, and the weight of an answer. They go in last, by the Orchestrator's exception to D-41, since SVC-0016 is built beside this.

## Out of scope
Methods, also on a value whose Type is written (0 steps in the three pull requests); the language's own names such as `new Response`, which need words of their own; where an import leads (1b).
