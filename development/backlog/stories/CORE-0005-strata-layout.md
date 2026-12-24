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
decisions: [D-01, D-11, D-25, D-34, D-46, D-51, D-61, D-62]
blocked_by_oq: []
acceptance:
  - "For a five-Part fixture, the position, size and height of every Block and sheet equal the values written in the test; the Scene lists the Parts, Files and Functions Plates in that order, also when one holds no Block"
  - "Every Part in the slot table given keeps its slot, a new Part takes the lowest free one in path order, and the table comes back with the new ones added; so two Pull requests with the same table place every Part alike"
  - "What only the base has is drawn too: a Part that holds a changed File is in its slot and flagged Removed, and a File or a Function has the base's lines"
  - "Every Block has an id that no other Block in the Scene has, and a Part or File at the same path, or a Function with the same File and qualified name, has the same id in the Scenes of two Pull requests; a Functions Block names its File's Block as its parent, a Files Block its Part's and a Parts Block none, and every parent named is in the Scene, for any generated input"
  - "No two Blocks on one Plate overlap, for any generated input of up to 200 Blocks"
  - "Height is held between 3 and 120: a Part of 11,825 Rust and TypeScript lines is 47.3 high, a File of 526 lines is 52.6, a Function of 30 lines is 30, and an empty File is 3"
  - "A Parts Block is Changed if a File of the Change set is in it, and Untouched otherwise; a Files Block carries its Kind and a Functions Block its Function change"
  - "A Part's label is its name, a File's its file name and a Function's the last part of its name; one over 24 characters becomes its first 23 and an ellipsis; the full name or path is kept beside each"
tasks:
  - "Slots"
  - "The three Plates"
  - "Heights, states and labels"
---

## Intent
You learn a map only if it holds still. Each Part keeps its place from one Pull request to the next, and the window draws a finished Scene without deciding anything.

## Interface
In: both Snapshots, the Change set, Kinds, Function changes and the slot table. Out: the `Scene` and the new slot table. The Scene lists its Plates from top to bottom, each with its name and its sheet, and then the Blocks, each with its Plate, its id and its parent. The slot table is keyed by parent and child: in slice 1a the parent is always none and the child is a Part (D-61).

## Notes
The grid, the sheets' heights and the order of Blocks are in D-51. An id holds the kind of thing. To that a Part's adds its path, a File's its path in the head, or in the base if only the base has it, and a Function's its File's id and its qualified name (D-61). A Function removed from a renamed File carries the old path in its `FunctionId`; the FileChange's old path leads to the File's Block, which is its parent, and it is placed by that Block's Part and path, with its first line and its line count from the base. Two Functions of one File with the same first line are ordered by qualified name. The generated input for the ids must be consistent: a root Part in both Snapshots, no two Parts with one path in the same Snapshot, and every Function change in a File of the Change set. The root Part is still a parent, so “no parent” is a value of its own and never the root. D-51 may be amended by what APP-0001 shows, so read its outcome first if it is there. A Part's lines count only Rust and TypeScript Files: `.rs`, `.ts`, `.tsx`, `.mts` and `.cts`.

## Out of scope
The camera and the colours (APP-0002). Which Step holds a File (SVC-0005).
