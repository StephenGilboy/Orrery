---
id: SVC-0009
context: service
epic: SVC
title: An open Function with its places
status: done
type: shell
wave: 20
branch: story/SVC-0009-an-open-function-in-place
model_tier: mid
paths:
  - "crates/service/src/api/**"
  - crates/service/tests/inside.rs
depends_on: [SVC-0008, CORE-0012]
decisions: [D-11, D-53, D-80, D-94, D-120, D-121, D-122, D-137, D-160, D-161, D-164, D-165, D-171]
blocked_by_oq: []
acceptance:
  - "Opening claims_for_routed of a built Pull request like #565 gives the floors, places and lines that CORE-0012 gives for SVC-0008's tree, with what goes in and out, the calls that were left out, whether something else changed and the id of the Pull request, but for the lines of what is used, until IDX-0006 gives them (FU-0151)"
  - "The window can name every type in the answer through the service alone"
  - "Asked for again, the answer is equal and nothing is read, parsed or laid out again"
  - "Each refusal of SVC-0008 comes through as it is"
  - "If one Commit can't be taken apart, the steps of the other have their places too, beside which one is missing and why"
  - "What is kept counts the places too: none of the crafted Functions that were measured asks for more memory than the estimate, and a test holds the 128 MB"
tasks:
  - "The places in the answer"
---

## Intent
The window gets an open Function ready to be drawn, and has nothing left to work out.

## Interface
SVC-0008's answer, with an `InsideInPlace` wherever it has steps: CORE-0011's list and CORE-0012's floors beside it.

## Notes
`app` may use the service and not the Core (`development/architecture.md`), so this is where the two meet.

## Out of scope
Drawing (APP-0013).
