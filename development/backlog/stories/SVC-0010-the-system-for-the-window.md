---
id: SVC-0010
context: service
epic: SVC
title: The whole System for the window
status: done
type: shell
wave: 19
branch: story/SVC-0010-the-system-for-the-window
model_tier: mid
paths:
  - "crates/service/src/open/**"
  - "crates/service/src/api/**"
  - "crates/service/src/lib.rs"
  - "crates/service/tests/**"
  - "crates/app/tests/panels/answers.rs"
depends_on: [CORE-0014, STO-0003, SVC-0005]
decisions: [D-11, D-53, D-84, D-94, D-136, D-137, D-140, D-145]
blocked_by_oq: []
acceptance:
  - "With a built Pull request open, the query gives the World that CORE-0014 gives for its two Snapshots, with the id of the Pull request, and the window can name every type in it through the service alone"
  - "New groups have their slots kept, and after a restart, and in another Pull request of the same Repository, they stand in the same places"
  - "If the slots can't be kept, the World is there all the same and the warning of slice 1a says that places may differ"
  - "The World is made once for an open Pull request, not again for a second query, and not while the state or the diff is asked for"
  - "Given a Function's Block id of slice 1a, the answer finds the same Function in the World, and the other way round"
  - "With no Pull request open the answer is NotOpen"
tasks:
  - "The query"
  - "Slots that last"
---

## Intent
The window can ask for the whole System with everything in its place, and has nothing left to work out.

## Interface
`service.world()`, beside the other queries of SVC-0005. In its answer, `function(&BlockId)` finds a Function and the way to it.

## Notes
The World is made while opening (D-145). Opening #565 takes 0.8 seconds cold on the Mac mini and 0.18 warm on an earlier commit; say in the notes what it takes with this. It touches the same folder as SVC-0008, so the two aren't built at the same time.

## Out of scope
Drawing. The inside of a Function (SVC-0009).
