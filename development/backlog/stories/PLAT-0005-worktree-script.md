---
id: PLAT-0005
context: Platform
epic: PLAT
title: The worktree script
type: platform
wave: 1
branch: story/PLAT-0005-worktree-script
model_tier: mid
paths:
  - development/scripts/new-worktree.sh
  - "development/scripts/tests/worktree/**"
  - ".gitignore"
depends_on: [PLAT-0001]
decisions: [D-30, D-40]
blocked_by_oq: []
acceptance:
  - "Given a story id, the script fetches main and creates .worktrees/<branch> on a new branch cut from it, named by the story's branch field"
  - "With --branch it uses that name instead"
  - "An id with no story file on main is refused, and so is text that is not a story id"
  - "A branch or a folder that already exists is refused"
  - "After any refusal, and when main can't be fetched, no branch and no folder has been made and the exit code is 1"
tasks:
  - "Port the script"
  - "Port its tests"
---

## Intent
Each story is built in a folder of its own, so two builders on one machine never share a working tree.

## Interface
`new-worktree.sh <ID> [--branch NAME]`

## Notes
Ported from Polyphony's `new-worktree.sh`, 54 lines with 110 of tests. One pull request. It changes `development/scripts/`, so Stephen merges it.

## Out of scope
Removing old worktrees.
