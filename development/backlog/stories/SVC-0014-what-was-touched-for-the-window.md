---
id: SVC-0014
context: service
epic: SVC
title: What was touched, for the window
status: done
type: shell
wave: 25
branch: story/SVC-0014-what-was-touched-for-the-window
model_tier: mid
paths:
  - "crates/service/src/open/**"
  - "crates/service/src/api/**"
  - "crates/service/src/lib.rs"
  - "crates/service/tests/**"
  - "crates/app/tests/panels/answers.rs"
depends_on: [CORE-0019, SVC-0005]
decisions: [D-11, D-53, D-94, D-145, D-181, D-187]
blocked_by_oq: []
acceptance:
  - "With a built Pull request open, the query gives the list that CORE-0019 gives for it, with the id of the Pull request, and the window can name every type in it through the service alone"
  - "Given a File or a Function of the list, the window finds the change of it in the diff of its Step, and the same Function in the World, and the other way round; a change in a File of tests or documents, and the lines outside every Function, have no row of their own and lead to that of their File"
  - "The list is made once for an open Pull request, and a second query shares it"
  - "With no Pull request open the answer is NotOpen"
  - "On Polyphony's #538 making it takes at most 0.5 ms, in a release build in an agent's cloud container"
tasks:
  - "The query"
---

## Intent
The window can ask what a Pull request touched and has nothing left to work out.

## Interface
`service.touched()`, beside `service.world()`. Its `TouchedAnswer` has `file` and `function`, which find a row by the path of a File and by the id of a Function.

## Notes
The World is made while opening (D-145), and this can be made beside it. Not at the same time as SVC-0015: both change `crates/service/src/api`.

## Out of scope
Drawing (APP-0031). Telling Claude: the tool `steps` already gives the Files of every Step.
