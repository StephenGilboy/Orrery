---
id: PLAT-0002
context: Platform
epic: PLAT
title: Backlog lint and the readiness table
status: done
type: platform
wave: 2
branch: story/PLAT-0002-backlog-lint
model_tier: mid
paths:
  - development/scripts/backlog-lint.py
  - development/scripts/lib/front_matter.py
  - "development/scripts/tests/backlog-lint/**"
  - development/scripts/tests/gate/support.py
  - development/scripts/tests/gate/test_report.py
  - development/backlog/readiness.md
  - check.sh
depends_on: [PLAT-0009]
decisions: [D-33, D-37, D-39, D-40, D-63, D-93]
blocked_by_oq: []
acceptance:
  - "The lint exits 0 on the backlog as it is on main, and check.sh runs it"
  - "It fails on a story with a missing field, an unknown field, a value outside the template's lists or anything in blocked_by_oq, and names the file and the field; status: done is allowed and may be left out"
  - "It fails on a story whose depends_on names no story, whose epic is not one of the eight, or whose id another story has"
  - "It fails on a decision number that has no file in requirements/decisions/ or development/decisions/, on a number used by two files, and on a decision file whose heading has another number than its name"
  - "It fails on a loop of dependencies and names the stories in it, in order"
  - "It fails when the readiness table differs from the stories; with --write it regenerates the table between its markers and leaves every other byte of the file as it was"
  - "It fails on a file that is not UTF-8 or whose front matter does not parse, with the line, and still checks the other files; a story that depends on that one is not at fault"
tasks:
  - "The front matter reader and the field checks"
  - "The checks on references, decisions and loops"
  - "The table and --write"
  - "The step in check.sh"
---

## Intent
Story files are checked by a script, so a wrong dependency or a missing decision is found before a builder starts from it. The same script writes the table that says what can start next.

## Interface
`python3 -I development/scripts/backlog-lint.py [--root DIR] [--write]`. Exit 0 clean, 1 with one finding a line, 2 on bad usage.

## Notes
- Build only the refusals above. Polyphony's `backlog-lint.py` is where the reasons are, not a file to copy: it has 991 lines and 983 of tests, for many more rules. Its strict front matter reader is worth taking nearly whole. Left out: the contexts table of its D-31, release tags, the checks on plans and the overlap of paths (FU-0002). Expect about 400 lines and 300 of tests, in one pull request, since only Stephen merges it.
- The scoreboard reads `status: done` in story files, so that spelling is fixed.
- The values allowed in `context` are the seven crate names and Platform.
- The markers in `readiness.md` are already in place, and its table was written by hand in this script's format.
- It changes `check.sh` and `development/scripts/`, so Stephen merges it.

## Out of scope
The worktree script (PLAT-0005). What a pull request may change (PLAT-0006).
