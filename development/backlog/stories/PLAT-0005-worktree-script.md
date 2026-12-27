---
id: PLAT-0005
context: Platform
epic: PLAT
title: The worktree script
status: done
type: platform
wave: 2
branch: story/PLAT-0005-worktree-script
model_tier: mid
paths:
  - development/scripts/new-worktree.sh
  - "development/scripts/tests/worktree/**"
  - ".gitignore"
  - AGENTS.md
depends_on: [PLAT-0009]
decisions: [D-30, D-40, D-93, D-109]
blocked_by_oq: []
acceptance:
  - "Given a story id, the script fetches main and creates .worktrees/<branch> on a new branch cut from it, named by the story's branch field"
  - "With --branch it uses that name instead"
  - "An id with no story file on main is refused, and so is text that is not a story id"
  - "A branch or a folder that already exists is refused, also when the branch is only on origin"
  - "After any refusal, when main can't be fetched or git fails halfway, no branch and no folder has been made and the exit code is 1"
  - "It works on the repository it is in, wherever it is called from, and always makes the folder in the main checkout"
  - "The new branch has no upstream"
security:
  - "Given a story id or a branch name that holds shell syntax or dots, or a link that leads elsewhere, when the script is called, then nothing is run and nothing is made outside .worktrees/"
tasks:
  - "Port the script"
  - "Port its tests"
---

## Intent
Each story is built in a folder of its own, so two builders on one machine never share a working tree.

## Interface
`new-worktree.sh <ID> [--branch NAME]`

## Notes
Ported from Polyphony's `new-worktree.sh`, 54 lines with 110 of tests. D-109 says where it differs. One pull request. It changes `development/scripts/`, so Stephen merges it.

## Out of scope
Removing old worktrees.
