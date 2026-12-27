---
id: STO-0003
context: store
epic: STO
title: Groups and Tours in the state file
status: done
type: domain
wave: 18
branch: story/STO-0003-groups-and-tours-in-the-state-file
model_tier: mid
paths:
  - "crates/store/src/state/**"
  - "crates/store/tests/**"
depends_on: [CORE-0014, CORE-0015, STO-0002]
decisions: [D-32, D-50, D-79, D-84, D-137, D-139, D-140, D-142, D-144]
blocked_by_oq: []
acceptance:
  - "A slot of a group under the System, and an event with a Tour, are kept and read back equal, beside the slots of Packages and the events of slice 1a"
  - "The state file has a new version; a file of any version before is migrated in one transaction with every slot and event kept, and one that is cut off in it is whole when it is opened again"
  - "An Orrery of the version before refuses the new file as newer and leaves it as it is, as shown with a file made by this one and the version check of the last"
  - "Of the Tours of a Pull request only the newest is kept"
tasks:
  - "The new version"
---

## Intent
Where each Application stands, and the Tour that Claude wrote, are there after a restart, and an older Orrery doesn't take the file for a damaged one.

## Interface
The functions of STO-0002, with one more version of the schema and its migration.

## Notes
A slot that can't be read makes the whole file a damaged one (D-84), and a change to an event's JSON is a new version too. So both come with one version, before anything writes either. A Tour has a subject of its own in the index, as a Narration has its Step.

## Out of scope
Who writes them (SVC-0010, SVC-0011).
