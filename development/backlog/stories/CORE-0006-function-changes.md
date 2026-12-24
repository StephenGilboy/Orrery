---
id: CORE-0006
context: core
epic: CORE
title: Function changes
status: done
type: domain
wave: 2
branch: story/CORE-0006-function-changes
model_tier: mid
paths:
  - "crates/core/src/change/functions/**"
  - crates/core/tests/function_changes.rs
depends_on: [CORE-0001]
decisions: [D-17, D-26, D-44, D-47, D-58, D-65, D-75]
blocked_by_oq: []
acceptance:
  - "A change only in the body is body, a pure deletion included; only in the doc is doc only; only in the signature is signature"
  - "Signature and body is signature, and doc and body is body"
  - "A Function that is in both Commits and has a body and no signature on either side is body if a line of it changed, or doc only if just its doc did"
  - "A Function only in the head is added and one only in the base is removed; one in both with no changed line is not reported; each method of a renamed impl is one removed and one added with no line"
  - "A Hunk that spans two Functions is split between them by line, and a line inside a nested Function counts for the innermost only; asked by side and number, each changed line names its Function change, or none"
  - "A changed line outside every Function stays with its File, and one between a Function's parts counts for a Function around it that holds it, or stays with the File"
  - "A File with no Hunks gives no Function change: not text on one side, or renamed with no edit to a path with another Indexer"
  - "In a File renamed with one edited body, one Function is body and no other is reported"
  - "A change in a test function inside a code File carries the test flag, and the File stays code"
  - "For any generated input, added and removed lines summed over Function changes and what stays with Files equal the Diff's totals, and the Strata layout takes the Function changes as they are; an empty Diff gives no Function changes"
  - "A Snapshot of another Commit, base and head swapped, and a File its Snapshot lacks are each refused with an error that names it"
tasks:
  - "Matching within a File"
  - "Attributing lines"
  - "The kinds of change"
---

## Intent
A real change is told apart from a reworded comment. In #565 that is the difference between the one Function that behaves differently and the one whose description was brought up to date.

## Interface
In: a `Diff` and the Functions of both Snapshots. Out: the `FunctionChange`s, and per File the lines that belong to no Function. It can also say which Function change an added or a removed line belongs to, or none: CORE-0009 uses that, so the rule is written once.

## Notes
The generated input for the last line must keep Hunks and Functions inside the File's lines, or the property says nothing.

## Out of scope
Matching a renamed or moved Function (open question 7).
