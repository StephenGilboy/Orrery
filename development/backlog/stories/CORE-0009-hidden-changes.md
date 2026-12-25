---
id: CORE-0009
context: core
epic: CORE
title: The lines of a diff with some changes hidden
status: done
type: domain
wave: 3
branch: story/CORE-0009-hidden-changes
model_tier: mid
paths:
  - "crates/core/src/change/lines/**"
  - crates/core/tests/diff_lines.rs
  - crates/core/tests/hidden_changes.rs
depends_on: [CORE-0003, CORE-0005, CORE-0006, CORE-0007]
decisions: [D-10, D-15, D-17, D-47, D-61, D-68, D-73, D-75]
blocked_by_oq: []
acceptance:
  - "A File shaped like #565's code File gives two changes in this order, a doc-only one of +7 −6 and a body one of +3 −8, each with the id of its Functions Block; one more line changed outside both gives a third, with the id of the Files Block"
  - "With nothing hidden the runs are those of CORE-0007, and every added or removed line names its change"
  - "With the doc-only change hidden, none of its removed lines is given, its added ones are context with a new number and no old one, and no run is left where only it had lines"
  - "In a Hunk that spans two Functions, hiding one leaves the other's lines marked"
  - "The whole File is one run that holds every line of the head, with the removed lines that are shown in their places; a File with every change hidden gives no line, whole or not, and so does one where only a change without lines is shown"
  - "A removed Function in a renamed File is hidden by the id of its Block, which has the File's new path; a Function change with no line is listed as +0 −0, after those that have lines, and hiding it alters no line"
  - "Hiding a change that the File does not have returns UnknownChange; a File with no Hunks and no Function change has no changes and gives no lines"
  - "For any generated File and any set hidden, the added and removed lines given equal the totals of the changes shown, and if one that has lines is shown, the whole File without its removed lines is the head's text"
tasks:
  - "The changes of a File, and which one a line belongs to"
  - "Hiding, then picking the runs"
  - "The whole File"
---

## Intent
You can read one change at a time, with the others out of the way, and never see a line marked that belongs to a hidden one. The window asks for it and draws the answer.

## Interface
In: a `ChangedFile`, which has a File's change and its Function changes; the bytes of its base and its head; the ids that are hidden; and three lines of context or the whole File. Out: the File's changes, which need neither the bytes nor what is hidden, each with its id and its Function change or the lines outside every Function; and the runs of CORE-0007, where an added or removed line also names its change.

## Notes
The types of CORE-0007 may grow for this; its tests keep every value they assert. The changes come in the order of their first line in the diff, as you meet them on the way down. Which Function a line belongs to is the rule of CORE-0006, used and not written again. The same goes for the runs of CORE-0007: hide first, then pick them. `map::Change` is something else, the input of the layout. The ids come from `core::map`, the one place that makes them (D-68).

## Out of scope
What is hidden at the moment (APP-0006). Marking lines that a hidden change added: the count above the diff says that something is hidden.
