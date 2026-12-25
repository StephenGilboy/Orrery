---
id: CORE-0007
context: core
epic: CORE
title: The lines of a diff
status: done
type: domain
wave: 2
branch: story/CORE-0007-diff-lines
model_tier: mid
paths:
  - "crates/core/src/change/lines/**"
  - crates/core/tests/diff_lines.rs
depends_on: [CORE-0001]
decisions: [D-10, D-15, D-40]
blocked_by_oq: []
acceptance:
  - "One Hunk in the middle of a File gives three context lines, its removed lines, its added lines and three context lines, each marked and carrying its old and new line number"
  - "At the start or the end of a File there are only as many context lines as the File has"
  - "Two Hunks six lines apart or fewer share one run and no context line appears twice; seven apart gives two runs"
  - "An added File gives only added lines and a deleted one only removed lines"
  - "A last line with no newline is marked as such, on the side that lacks it"
  - "A line that is not UTF-8 is shown with replacement characters and still counted"
  - "A Hunk that reaches past the end of its text returns RangeOutsideFile"
  - "For any generated pair of texts and Hunks, the added and removed lines given equal the Hunks' totals, and every unchanged line within three lines of a changed one is given once, and no other"
  - "Texts that are not those the Hunks came from, with an unchanged line that differs or with lines left over on one side, return OtherText"
  - "A File with no Hunks gives no lines, whatever its texts"
tasks:
  - "The line and run types"
  - "Context and joining"
  - "The property test"
---

## Intent
What you read in the diff pane is put together by one rule, tested apart from any drawing. The window and the Narrator get the same lines.

## Interface
In: a File's change (`FileChange`), and the bytes of its base and its head, empty for a side it doesn't have. Out: runs of lines, each `Added`, `Removed` or `Context` with its numbers and its text.

## Notes
The number of context lines is a constant of the Core, 3. CORE-0009 comes after this and hides some changes before the runs are picked, or gives the whole File in one run, so keep putting the lines in order apart from picking the runs. A carriage return at the end of a line stays part of its text. The caller, SVC-0005, vouches for the texts: OtherText can't notice every wrong one.

## Out of scope
Highlighting syntax or changed words. Hiding a change, and the whole File (CORE-0009).
