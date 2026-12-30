---
id: STO-0006
context: store
epic: STO
title: Explanations of Functions in the state file
status: done
type: domain
wave: 28
branch: story/STO-0006-explanations-of-functions
model_tier: mid
paths:
  - "crates/store/src/state/**"
  - "crates/store/tests/**"
depends_on: [CORE-0022, STO-0004]
decisions: [D-32, D-50, D-79, D-84, D-144, D-185, D-201, D-204]
blocked_by_oq: []
acceptance:
  - "An explanation at every limit is kept with its Pull request, its Function, its version (base or head) and its writer, and read back equal after the file is opened again"
  - "A second one for the same Function takes the place of the first; the 201st Function of a Pull request is refused and the 200 stay"
  - "The state file has the next version; a file of any version before is migrated in one transaction with all it holds, and a migration that is cut off leaves a file that is whole when it is opened again"
  - "A Function without one reads as that, and a Pull request without any counts 0; a stored one that can't be read, or that is about another Function than its row says, is told apart from none, and no log line holds a word of it"
  - "The Orrery of the version before refuses the new file as newer and leaves it as it is"
tasks:
  - "The new version and its table"
---

## Intent
What Claude wrote about a Function is there after a restart.

## Interface
Set one, read the one of a Function, and count those of a Pull request.

## Notes
If STO-0005 comes first, this is the version after that.

## Out of scope
Whether it still fits its Function: that is asked when it is read (SVC-0016).
