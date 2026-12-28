---
id: SVC-0014
context: service
epic: SVC
title: What was touched, for the window
type: shell
wave: 25
branch: story/SVC-0014-what-was-touched-for-the-window
model_tier: mid
paths:
  - "crates/service/src/open/**"
  - "crates/service/src/api/**"
  - "crates/service/tests/**"
  - "crates/app/tests/panels/answers.rs"
depends_on: [CORE-0019, SVC-0005]
decisions: [D-11, D-53, D-94, D-145, D-181]
blocked_by_oq: []
acceptance:
  - "With a built Pull request open, the query gives the list that CORE-0019 gives for it, with the id of the Pull request, and the window can name every type in it through the service alone"
  - "Given a File or a Function of the list, the window finds the change of it in the diff of its Step, and the same Function in the World, and the other way round"
  - "The list is made once for an open Pull request, and a second query shares it"
  - "With no Pull request open the answer is NotOpen"
  - "On Polyphony's #538 it adds at most 5 ms to an opening on the Mac mini"
tasks:
  - "The query"
---

## Intent
The window can ask what a Pull request touched and has nothing left to work out.

## Interface
`service.touched()`, beside `service.world()`.

## Notes
The World is made while opening (D-145), and this can be made beside it. Not at the same time as SVC-0015: both change `crates/service/src/api`.

## Out of scope
Drawing (APP-0031). Telling Claude: the tool `steps` already gives the Files of every Step.
