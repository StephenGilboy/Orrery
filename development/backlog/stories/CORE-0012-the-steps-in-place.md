---
id: CORE-0012
context: core
epic: CORE
title: Where the steps inside a Function stand
status: done
type: domain
wave: 18
branch: story/CORE-0012-the-steps-in-place
model_tier: mid
paths:
  - "crates/core/src/inside/**"
  - crates/core/src/walk/place.rs
  - crates/core/tests/inside_layout.rs
depends_on: [CORE-0011]
decisions: [D-11, D-61, D-80, D-119, D-121, D-122, D-137, D-142, D-160, D-161]
blocked_by_oq: []
acceptance:
  - "claims_for_routed before and after #565 has three sheets on the left, five steps in one row, and one sheet on the right, each at the position and size that D-122 and D-137 give, as written in the test"
  - "With 1, 5, 6, 7, 22 and 139 steps on a level there are 3 by 1, 5 by 1, 6 by 1, 3 by 3, 6 by 4 and 13 by 11 columns and rows, and every symbol is 0.6 as deep as it is wide"
  - "A step with steps inside has a floor of its own, 100 wide for its steps, and a diamond's floor has a band for each way, equally deep, with an empty one for a way without a step, and asked before them if its condition has steps inside; nine ways are seven bands and one that says 2 more, and whether something in those changed, also if it is only a line of what is used; eight ways with an asked band are asked, six ways and one that says 2 more"
  - "A diamond without a step in it has a floor only if both Commits have it and one of its ways came, went, now leaves or no longer does"
  - "Every step on a floor says whether it is the same, changed, only in the base or only in the head, and has one place whichever of the two is shown; each line of what is used says from which place to which, and in which of the two; one to or from a step in a way without a band leads to the band that stands for it, those that so become one are in both if they were in different ones, and one within such a band is not given"
  - "Each step has an id that is the same whenever the same two Commits are opened, and names the step or the Function it is in; it is the path of numbers that a View names a step by, and leads back to its step in the list, and to its place if it has one"
  - "The floors say whether something else in the Function changed, as CORE-0011 does, so that one in which no step, way, sheet, line or left-out call differs doesn't look unchanged"
  - "A Function without steps has its sheets and an empty floor"
  - "For any generated inside, no two things on a floor overlap and none reaches past it"
tasks:
  - "The floor, the rows and the sheets"
  - "Insides and ways"
---

## Intent
An open Function is laid out so that you can read what it does from left to right, and so that before and after lie on top of each other.

## Interface
In: CORE-0011's tree. Out: floors with what stands on them, in units of 100 by 60, ready to be scaled into the cube they belong to.

## Notes
The numbers are in D-122 with what D-137 changes in it after Stephen's walk of #565. The trial that he liked is at https://claude.ai/artifact/BVBMN8dxUYNt29nmzzRGu2. The floors above, from the System to a Function, are CORE-0014's.

## Out of scope
The levels above a Function. Colours and labels (APP-0013).
