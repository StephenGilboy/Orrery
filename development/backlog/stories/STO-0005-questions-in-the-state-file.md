---
id: STO-0005
context: store
epic: STO
title: Questions in the state file
type: domain
wave: 33
branch: story/STO-0005-questions-in-the-state-file
model_tier: mid
paths:
  - "crates/store/src/state/**"
  - "crates/store/tests/**"
depends_on: [CORE-0017, STO-0004]
decisions: [D-32, D-50, D-79, D-84, D-144, D-155]
blocked_by_oq: []
acceptance:
  - "100 Questions with their answers, the Annotations they keep and which one they reply to are kept with their Pull request and read back equal after the file is opened again"
  - "The state file has a new version; a file of any version before is migrated in one transaction with every slot and event kept, one that is cut off in it is whole when it is opened again, and the Orrery of the version before refuses the new file as newer and leaves it as it is"
  - "Of a Question that was asked, answered and removed, and was no reply, no row has its text, its answer or its copy of the Annotations any more; the Narration they came from is as it was"
tasks:
  - "The new version"
---

## Intent
What you asked and what was answered is there after a restart.

## Interface
The functions of STO-0002, with one more version of the schema.

## Notes
If it is built right after STO-0004, before anybody has used that version, the two can be one. The event of a removal replaces all else of its Question and stays, with the number alone (CORE-0017).

## Out of scope
Who writes them (SVC-0013).
