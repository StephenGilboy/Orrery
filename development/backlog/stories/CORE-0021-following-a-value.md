---
id: CORE-0021
context: core
epic: CORE
title: Following a value through a Function
type: domain
wave: 25
branch: story/CORE-0021-following-a-value
model_tier: mid
paths:
  - "crates/core/src/inside/**"
  - "crates/core/src/lib.rs"
  - "crates/core/tests/**"
  - "crates/index/src/inside/**"
  - "crates/index/tests/**"
  - "crates/service/tests/**"
  - "crates/app/src/zoom/**"
  - "crates/app/tests/zoom/**"
depends_on: [CORE-0020, IDX-0007, APP-0023]
decisions: [D-10, D-119, D-125, D-131, D-151, D-160, D-161, D-172, D-178, D-184]
blocked_by_oq: []
acceptance:
  - "A way says what it leaves, for Rust and TypeScript: return, throw, the ? of Rust, continue, break out of a loop and out of a labelled block, each also in a closure or async block, a throw in a try with a catch, a return in a try with a finally, and a break or continue with the label of an outer loop"
  - "Two versions of a way that differ only in what they leave have a changed way"
  - "On publishing of #710, written by hand as a tree, the stops of slug on its own floor are 13 and are bytesFor, typeof text, publishPageIndex, !next.ok, unchanged, nextPageIndexQuestion, gate, stop !== undefined, signAndSwap, typeof done, recordListed, dropDraftIf and pagePublishedAnswer; those of gate are 2, gate and stop !== undefined, and Every step has 18"
  - "For each stop the answer has which of its uses belong to the value, the step or input that each comes from, and how many steps further in belong to it"
  - "A step that belongs to the value only further in is a stop; inside it the stops are those of its own floor; a step that only stands behind a check that uses the value isn't one"
  - "A step can end the call if one of its ways or a ? of its own does, and one with such a step further in says that; in readR2 of #538, written by hand, r === null does neither, and the loops around the throw say that something in them does"
  - "For generated Functions with nested steps and loops the stops are those that a slow second reading finds, by going from every step back to every input"
  - "With 2,000 steps and 100,000 lines of use a value is followed in at most 8 ms on the Mac mini, and the time grows no faster than the steps and lines together"
tasks:
  - "What a way leaves, in both languages"
  - "The stops of a value"
---

## Intent
From one thing that goes into a Function the window knows every step that has to do with it, in order, and at each step whether the call can end there.

## Interface
`Way::leaves` becomes `Option<Leaves>` with `Call`, `Callback`, `Round`, `Loop`, `Block` and `Catch`. `ComparedInside::follow(input: ListedInput, side: Side, floor: Option<&InnerPath>) -> Vec<Followed>`. Not called `Stop`, which the Glossary has for a Function on a Path.

## Notes
- Two pull requests: first the ways, which touch both Indexers, then the stops.
- In the app only what doesn't compile without it: a band's `leaves` gets the words of D-184.
- `crates/index/tests/inside_*.rs` have generated Functions that are run (`made_up`). The new words can be checked against them.
- It changes `crates/core/src/inside` as CORE-0020 does, so it comes after that (D-41).
- What a value turns into when it is changed in place stays FU-0154.

## Out of scope
Drawing (APP-0034). Real values (FU-0171).
