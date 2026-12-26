---
id: SVC-0008
context: service
epic: SVC
title: Open a Function
type: shell
wave: 19
branch: story/SVC-0008-open-a-function
model_tier: mid
paths:
  - "crates/service/src/api/**"
  - crates/service/tests/inside.rs
  - crates/service/tests/queries.rs
depends_on: [SVC-0005, CORE-0011, IDX-0004, IDX-0005]
decisions: [D-10, D-11, D-17, D-53, D-80, D-92, D-94, D-119, D-120, D-121]
blocked_by_oq: []
acceptance:
  - "With a built Pull request open whose one change is that of claims_for_routed in #565, opening the Function by its Block's id gives CORE-0011's tree for it, equal to the written one, and the id of the Pull request"
  - "A Function that didn't change opens too, with every step the same; one that was added or removed has its steps on one side only; one in a renamed File is compared with itself at the old path"
  - "Asked for again while the Pull request is open, the answer comes without the File being read or parsed again, and opening another Pull request forgets it; at most 64 answers are kept, and the one asked for longest ago goes first"
  - "A Function in neither Snapshot is refused with UnknownFunction, and with no Pull request open the answer is NotOpen"
  - "NoBody, NotUnderstood, TooManySteps and TooDeep reach the caller as they are, with the side they are on; if only one side can't be read, the other is still given"
  - "A blob that is gone from the Repository, and an Indexer with no thread, give a typed error, and the next call tries again"
  - "While a File of 2 MB is being taken apart, the queries for the state and the diff still answer"
  - "Each opening writes one log line with its duration, the number of steps and the outcome, and no source text"
security:
  - "Given a name or a path that is in neither Snapshot, when it is opened, then it is refused, though a File of that name is in the checkout"
  - "Given an open Function, when the Repository is compared with its state before, then nothing in it has changed"
tasks:
  - "The query"
  - "What is kept, and what is refused"
---

## Intent
The window can ask for the inside of any Function in the open Pull request and get both Commits compared in one answer.

## Interface
`service.inside(&BlockId)`, beside the other queries of SVC-0005.

## Notes
D-120 says why nothing of this is in the Snapshot, and amends D-94 for the log line and the answers that are kept. The first real call from the window comes with the zoom, which is still a chunk; before it, PLAT-0010 is the first that runs it on real code. A Function named twice in a File, such as `T::f#2`, is compared by that name, as the Function changes are.

## Out of scope
Giving the steps to Claude. Where the steps stand (SVC-0009).
