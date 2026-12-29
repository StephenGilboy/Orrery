---
id: CORE-0021
context: core
epic: CORE
title: Following a value through a Function
status: done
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
  - "crates/service/src/api/inside/**"
  - "crates/service/tests/**"
  - "crates/app/src/zoom/**"
  - "crates/app/tests/**"
  - "crates/app/examples/**"
  - "development/design/pull-request-view.md"
depends_on: [IDX-0007, APP-0023]
decisions: [D-10, D-119, D-125, D-131, D-151, D-160, D-161, D-172, D-178, D-179, D-180, D-184]
blocked_by_oq: []
acceptance:
  - "A way says what it leaves, for Rust and TypeScript: return, throw, the none way of an ok_or before a ?, continue, break out of a loop, a switch and a labelled block, each also in a closure or async block, a throw in a try with a catch, a return in a try with a finally, and a break or continue with the label of an outer loop"
  - "A step that isn't a decision says what its ? leaves: the call, or the callback for one in an async block or a closure, and with both the call"
  - "In const t = draft ? f(slug) : g(slug); use(t) the stops of slug are the decision and use, and the same for what a loop, a filter or a map gives"
  - "Two versions of a way that differ only in what they leave have a changed way"
  - "On publishing of #710, written by hand as a tree, the stops of slug on its own floor are 13 and are bytesFor, typeof text, publishPageIndex, !next.ok, unchanged, nextPageIndexQuestion, gate, stop !== undefined, signAndSwap, typeof done, recordListed, dropDraftIf and pagePublishedAnswer; those of gate are 2, gate and stop !== undefined, and Every step has 18"
  - "For each stop the answer has which of its uses belong to the value, the step or input that each comes from, and how many steps further in use it"
  - "A step that belongs to the value only further in is a stop; inside it the stops are those of its own floor; a step that only stands behind a check that uses the value isn't one"
  - "A step can end the call if one of its ways or a ? of its own does, and one with such a step further in says that; in readR2 of #538, written by hand, r === null does neither, and the loops around the throw say that something in them does. A way without a leave of its own that has if b { return 1 } else { return 2 } says that something on it does, and so does Some(x) => load(x)?, which doesn't leave itself"
  - "The value to begin with is slug for publishing, the first input with a plain Type that a step uses: text, a number or a boolean, in both languages, also as a reference, an option or a union with undefined; without one the first that a step uses, and without that none"
  - "For generated Functions with nested steps and loops the stops are those that a slow second reading finds, by going from every step back to every input, through what it uses and through the steps inside those, but from a step to the one it is inside of only through what that one uses, and for a step in its closures, unless it is a loop, without what only those name"
  - "A step says which of the values it uses are named only in closures given to it, for Rust and TypeScript"
  - "With 2,000 steps and 100,000 lines of use a value is followed in at most 8 ms on the Mac mini, and the time grows no faster than the steps and lines together"
tasks:
  - "What a way leaves, in both languages"
  - "What closures alone name, where a call can end, and the first value"
  - "The stops of a value"
---

## Intent
From one thing that goes into a Function the window knows every step that has to do with it, in order, and at each step whether the call can end there.

## Interface
`Way::leaves` becomes `Option<Leaves>` with `Call`, `Callback`, `Round`, `Loop`, `Switch`, `Block` and `Catch`, and so does `may_leave` of a step, also in `StepInCommit`.

```rust
impl ComparedInside {
    pub fn follow(&self, value: Option<ListedInput>, side: Side, floor: Option<&InnerPath>) -> Vec<Followed>;
    pub fn first_value(&self, side: Side) -> Option<ListedInput>;
}
pub struct Followed { pub id: InnerPath, pub step: ListedStep, pub uses: Vec<Giver>, pub further_in: usize }
pub enum CanEnd { Here, Inside }
impl ComparedStep { pub fn can_end(&self, side: Side) -> Option<CanEnd>; }
impl ComparedWay  { pub fn can_end_inside(&self, side: Side) -> bool; }
```
`InnerStep` and `StepInCommit` get `only_in_closures`.

Without a value it gives every step. Not called `Stop`, which the Glossary has for a Function on a Path.

## Notes
- Three pull requests: first the ways, which touch both Indexers, then what closures alone name with the small answers, then the stops.
- In the app only what doesn't compile without it: a band's `leaves` gets the words of D-184.
- `crates/index/tests/inside_*.rs` have generated Functions that are run (`made_up`). The new words can be checked against them.
- It needs nothing of CORE-0020, but both change `crates/core/src/inside`, so they aren't built at the same time (D-41). This one goes first: following a value is what Stephen waits for.
- What a value turns into when it is changed in place stays FU-0154.

## Out of scope
Drawing (APP-0034). Real values (FU-0171).
