---
id: STO-0004
context: store
epic: STO
title: Annotations in the state file
status: done
type: domain
wave: 21
branch: story/STO-0004-annotations-in-the-state-file
model_tier: mid
paths:
  - "crates/store/src/state/**"
  - "crates/store/tests/**"
depends_on: [CORE-0016, STO-0003]
decisions: [D-32, D-50, D-79, D-84, D-144, D-153, D-157]
blocked_by_oq: []
acceptance:
  - "A Narration with eight Annotations is kept and read back equal after the file is opened again"
  - "The state file has version 4. A file of any version before is migrated in one transaction with every slot and event kept, its Narrations read as ones without Annotations, and a migration that is cut off leaves a file that is whole when it is opened again"
  - "The Orrery of version 3 refuses the new file as newer and leaves it as it is, as shown with a file made by this one and the version check of the last"
tasks:
  - "The new version"
---

## Intent
What Claude wrote about the lines is there after a restart, and an older Orrery refuses the file, where it would otherwise read the Narration and lose its Annotations in silence.

## Interface
The functions of STO-0002, with one more version of the schema.

## Notes
No table changes and no row is written anew: the JSON of an event has one more field, and that alone is a new version (D-144). If another story has taken version 4 by then, this is the next.

## Out of scope
Who writes them (SVC-0012).
