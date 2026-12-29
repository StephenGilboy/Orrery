---
id: IDX-0008
context: index
epic: IDX
title: Whether what a step calls is in the same File
status: done
type: domain
wave: 26
branch: story/IDX-0008-where-a-called-function-is
model_tier: mid
paths:
  - "crates/core/src/inside/**"
  - "crates/core/tests/**"
  - "crates/index/src/inside/**"
  - "crates/index/src/functions/**"
  - "crates/index/tests/**"
  - "crates/service/src/**"
  - "crates/service/tests/**"
  - "crates/app/tests/**"
  - "crates/app/examples/**"
depends_on: [CORE-0021]
decisions: [D-10, D-83, D-119, D-125, D-131, D-151, D-160, D-172, D-178, D-183, D-186, D-198]
blocked_by_oq: []
acceptance:
  - "In publishing of page-tools.ts of #710 ready, bytesFor and signAndSwap are in this File, with the name of the Function; publishPageIndex is imported; gate, a parameter, and recordListed, a method of ctx.store, are not known"
  - "In this Function: again in grantsPage.lockdown of #538, a closure bound once; a name bound twice there, or to anything but a closure or an inner function, is not known"
  - "Never in this File and never imported: a name bound by const { draft } = ctx, by a closure's parameter, by a loop, by a match arm, by an inner function, by a use in the body, or by a parameter or a const of a Function that this one stands in, where the File has or imports the same name"
  - "Never in this File: a method of the same last name such as Store.get for get(), a Function of an inner or outer mod in Rust, one of two with the same name, self.x() and this.x(); a::b() and new A() are imported if a or A is or if a is crate, and otherwise not known"
  - "A step with several calls, and an operator with a call in it, is not known; one that calls nothing, a decision, a loop and a list call have no answer at all"
  - "Every answer for all Functions of Polyphony that says in this File names a Function that the File has; the share not known in #710, #565 and #538 is at most 27.5% in TypeScript and 51.4% in Rust, two points more than in D-186, and is in the notes; and thirty of them picked at random, twenty of them in Rust, are right when read by hand"
  - "Opening a Function takes at most a tenth longer than before on the largest Files of Polyphony, and a hostile File with 50,000 names bound and 50,000 calls is opened within the 60 seconds that the hostile Functions of the Indexer's tests have"
  - "Two steps that differ only in called are the same, and the comparison has the answer of each Commit"
tasks:
  - "What binds a name, in both languages"
  - "Free Functions and imports of the File"
---

## Intent
You can see which calls stay in the file that you are reading, and the window never says it where it isn't certain.

## Interface
`InnerStep::called: Option<Called>` with `InFunction`, `InFile(QualifiedName)`, `Imported` and `NotKnown`.

## Notes
- `names.rs` of the Indexer knows already what a name means at a place, for the lines of use.
- It changes the same files as CORE-0022 and APP-0030, so none of them is built beside another (D-41).
- Not beside APP-0034 or SVC-0016 either, which change `crates/service` (D-41).
- In `crates/service` and the tests and examples of `app` only what doesn't compile without it, and the estimate of D-165 if a step gets larger.

Not built beside SVC-0017 either, which has the same paths in `core` and `service` (D-41).

## Out of scope
Where an import leads, methods and callers (1b).
