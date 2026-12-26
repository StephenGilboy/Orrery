---
id: CORE-0014
context: core
epic: CORE
title: The whole System in place
type: domain
wave: 17
branch: story/CORE-0014-the-system-in-place
model_tier: mid
paths:
  - "crates/core/src/world/**"
  - "crates/core/src/map/**"
  - "crates/core/src/lib.rs"
  - "crates/core/tests/world.rs"
  - "crates/core/tests/world/**"
  - "crates/store/src/state/**"
  - "crates/store/tests/**"
depends_on: [CORE-0013, CORE-0008, STO-0002]
decisions: [D-11, D-32, D-61, D-84, D-122, D-124, D-127, D-128]
blocked_by_oq: []
acceptance:
  - "A written Pull request like #565, with fourteen groups, two of them opened up in the test, gives each group, area, File and Function the place, size and height that D-128 gives, as written in the test"
  - "A File of tests or without Functions that didn't change isn't there and is counted, by which of the two it is; one that changed is there; a test in a File of code is there only if it changed, and is counted otherwise"
  - "1, 5, 6, 20, 78 and 109 things on one floor have the columns, rows and sizes of D-128's rule for rows; so have areas with 40, 16 and 2 Files"
  - "Each group has a slot under no parent, by an id that can't be mistaken for a Package's; a new group takes the lowest free slot and the others keep theirs; slot 15 makes the floor 10 by 6"
  - "A File or a Function that only one Commit has says which, and has one place whichever is shown; a renamed File is one thing, at its path in the head"
  - "Every thing says whether its code changed, only something else in it did, or nothing, and which Steps it holds, also for what lies inside it"
  - "The state file with slots of groups has a new version, so an older Orrery refuses it as newer and leaves it as it is; a file of the version before is migrated with every slot and event kept"
  - "For any generated pair of Snapshots, no two things on a floor overlap, none reaches past it, each drawn File is in one group and each drawn Function in its File"
  - "With 10,000 Files and 100,000 Functions the time grows no faster than n log n, measured in the test's own bound"
tasks:
  - "The groups and their slots"
  - "Areas and Files"
  - "Functions, and what is left out"
  - "The new version of the state file"
---

## Intent
The map can show the whole System and not only what changed: every Application, its Files and their Functions, each in one place.

## Interface
```rust
pub fn place_world(change: &Change<'_>, groups: &[PackageGroup], slots: &SlotTable) -> Result<(World, SlotTable), MapError>;
```
A `World` is a tree of floors with what stands on them, in units of 100 by 60 (D-122). The names are the builder's to improve.

## Notes
- The Scene of slice 1a and `lay_out` stay until APP-0017 takes them out.
- A slot that can't be read makes the whole state file a damaged one (D-84). Without a new version an older Orrery would set your marks aside, so the version is part of this story and not left for later.
- Slots of Packages stay in the file. Nothing reads them any more once Strata goes.
- The groups come from both Commits (D-124), so do the Files and Functions.
- #538, with 64 changed Files, is the case that Strata couldn't show (FU-0084). Put its numbers of Files a Package in the test.

## Out of scope
The inside of a Function (CORE-0012). Names, colours and pins (APP-0016).
