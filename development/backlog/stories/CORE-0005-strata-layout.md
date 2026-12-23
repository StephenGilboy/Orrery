---
id: CORE-0005
context: core
epic: CORE
title: The Strata layout
type: domain
wave: 2
branch: story/CORE-0005-strata-layout
model_tier: mid
paths:
  - "crates/core/src/map/**"
  - crates/core/tests/map.rs
depends_on: [CORE-0001]
decisions: [D-01, D-11, D-25, D-34, D-46, D-51]
blocked_by_oq: []
acceptance:
  - "For a five-System fixture, the position, size and height of every Block and sheet equal the values written in the test"
  - "Every System in the slot table given keeps its slot, a new System takes the lowest free one in path order, and the table comes back with the new ones added; so two Pull requests with the same table place every System alike"
  - "A System that exists only in the base and holds a changed File is drawn in its slot and flagged Removed"
  - "A File or a Function that only the base has is drawn with the base's lines"
  - "No two Blocks on one Plate overlap, for any generated input of up to 200 Blocks"
  - "Height is held between 3 and 120: a System of 11,825 Rust and TypeScript lines is 47.3 high, a File of 526 lines is 52.6, a Function of 30 lines is 30, and an empty File is 3"
  - "A Systems Block is Changed if a File of the Change set is in it, and Untouched otherwise; a Files Block carries its Kind and a Functions Block its Function change"
  - "A System's label is its name, a File's its file name and a Function's the last part of its name; one over 24 characters becomes its first 23 and an ellipsis; the full name or path is kept beside each"
tasks:
  - "Slots"
  - "The three Plates"
  - "Heights, states and labels"
---

## Intent
You learn a map only if it holds still. Each System keeps its place from one Pull request to the next, and the window draws a finished Scene without deciding anything.

## Interface
In: both Snapshots, the Change set, Kinds, Function changes and the slot table. Out: the `Scene` and the new slot table.

## Notes
The grid, the sheets' heights and the order of Blocks are in D-51. D-51 may be amended by what APP-0001 shows, so read its outcome first if it is there. A System's lines count only Rust and TypeScript Files: `.rs`, `.ts`, `.tsx`, `.mts` and `.cts`.

## Out of scope
The camera and the colours (APP-0002). Which Step holds a File (SVC-0005).
