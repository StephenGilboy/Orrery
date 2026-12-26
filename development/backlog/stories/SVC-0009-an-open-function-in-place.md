---
id: SVC-0009
context: service
epic: SVC
title: An open Function with its places (after HUMAN-04)
type: shell
wave: 20
branch: story/SVC-0009-an-open-function-in-place
model_tier: mid
paths:
  - "crates/service/src/api/**"
  - crates/service/tests/inside.rs
depends_on: [SVC-0008, CORE-0012]
decisions: [D-11, D-53, D-80, D-94, D-120, D-122]
blocked_by_oq: []
acceptance:
  - "Opening claims_for_routed of a built Pull request like #565 gives the floors, places and lines that CORE-0012 gives for SVC-0008's tree, with what goes in and out, the calls that were left out and the id of the Pull request"
  - "The window can name every type in the answer through the service alone"
  - "Asked for again, the answer is equal and nothing is read, parsed or laid out again"
  - "Each refusal of SVC-0008 comes through as it is"
tasks:
  - "The places in the answer"
---

## Intent
The window gets an open Function ready to be drawn, and has nothing left to work out.

## Interface
SVC-0008's answer with CORE-0012's floors beside the tree.

## Notes
`app` may use the service and not the Core (`development/architecture.md`), so this is where the two meet. It waits for CORE-0012, which waits for Stephen's walk of #565 (HUMAN-04).

## Out of scope
Drawing (APP-0013).
