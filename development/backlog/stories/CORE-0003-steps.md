---
id: CORE-0003
context: core
epic: CORE
title: Steps in Reading order
type: domain
wave: 3
branch: story/CORE-0003-steps
model_tier: mid
paths:
  - "crates/core/src/steps/**"
  - crates/core/tests/steps.rs
depends_on: [CORE-0002, CORE-0006]
decisions: [D-15, D-26, D-46, D-49, D-65]
blocked_by_oq: []
acceptance:
  - "Code, tests and paper trail together give three Steps in that order, titled What changed, The proof and The paper trail; a Pull request with only Markdown gives one Step"
  - "Code in two Packages gives two What changed Steps, ordered by Package path, each naming its Package; tests in three Packages still give one Step, its Files grouped by Package"
  - "The Function changes of a File come with it in its Step"
  - "Every Hunk of the Diff is in exactly one Step, for any generated input, and a Step list with a Hunk left out or used twice is refused with HunkNotCovered or HunkRepeated"
  - "A File with no Hunks is in the Step of its Kind: a binary File, one too large, a link or submodule, a rename with no edit, a mode-only change"
  - "A deleted code File is in the Step of the Package it had in the base"
  - "The same input in any order gives the same Steps with the same keys and the same StepContents, for any shuffle"
  - "An empty Diff returns EmptyChange"
tasks:
  - "The Step type and its key"
  - "Grouping and order"
  - "The check that nothing is left out"
---

## Intent
A Pull request becomes a short list of stops in an order that makes sense to read. That every Hunk is in exactly one of them is the guarantee the walkthrough rests on.

## Interface
`Step`: key, title, Package or none, and its Files with their Hunks and Function changes. It gives its `StepContents`, which the Opened event stores (D-49). The list can say which Step holds a path; SVC-0005 uses that for the map.

## Notes
Numbers are positions in the list, counted from 1. Keys are D-49's: `code:<Package path>`, `tests`, `paper-trail`. The root's Package path is empty, so it sorts first.

## Out of scope
What a change reaches (milestone 1b). Splitting a Step finer than by Package.
