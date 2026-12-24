---
id: GIT-0001
context: git
epic: GIT
title: The Diff between two Commits
status: done
type: shell
wave: 3
branch: story/GIT-0001-diff
model_tier: mid
paths:
  - crates/git/Cargo.toml
  - "crates/git/src/changes/**"
  - crates/git/tests/changes.rs
depends_on: [GIT-0003]
decisions: [D-14, D-15, D-22, D-35, D-44, D-58, D-65, D-67, D-74]
blocked_by_oq: []
acceptance:
  - "A modified File's Hunks equal the old and new line ranges git gives, written in the test, with no context lines; one fixture inserts a block that starts and ends with the same line, where a plain diff places the Hunk elsewhere"
  - "An added File is one Hunk with every line added, and a deleted File one Hunk with every line removed"
  - "A renamed File is reported once, carrying both paths; a rename with no edit and a mode-only change are listed with no Hunks. Renames are those that git 2.44 and later find by default, but for more than a hundred equal Files, for an edited one over 2 MB, and where git takes different lines of a large File for equal (D-74)"
  - "A binary File, one over 2 MB, a changed link and a changed submodule are listed and flagged, with no Hunks, whichever side is so"
  - "Added and removed totals per File equal the numbers written in the test"
  - "An unknown commit id returns UnknownCommit, and a shallow clone that lacks the base returns MissingObject"
  - "The result is the same whatever the Repository's config says about the diff algorithm or renames"
  - "Two Commits with the same Files give a Diff with none, and an entry that a tree leaves out is a problem of the Diff"
security:
  - "Given a Repository whose config and attributes name an external diff, a text conversion and a filter that would each write a marker file, when its Diff is read, then no marker exists and the Hunks are those of the stored bytes"
  - "Given Files made to be slow to compare, when their Diff is read, then TooManyBytes or TooMuchWork comes back before the work is done, or a problem says that not all renames were looked for"
  - "Given any bytes in two Files, when their Diff is read, then nothing panics, and for two texts the base with its Hunks applied gives the head"
tasks:
  - "Files changed and renames"
  - "Hunks and totals"
  - "The security fixture"
---

## Intent
Everything the walkthrough shows starts from which lines differ. Hunks sit where git puts them, but for a rare File (D-58), and nothing is run to get them.

## Interface
In: an opened Repository and two Commit ids, any two. Out: a `Diff`.

## Notes
- Git's default diff algorithm and its rename threshold of 50% are set in code. No config or attribute is asked, and nothing converts a File: the code for that is not compiled in (D-67).
- The Hunks come from `gix-imara-diff`: Myers, then the slider heuristics. Over 400 Commits of Polyphony, 6,784 File diffs, plain Myers placed 844 of them elsewhere than git and this one 11; two Files differ in totals either way (D-58). Placement decides which Function a line belongs to. That crate finds no renames, so they are found here (D-74).
- Write the expected ranges and numbers in the tests from real `git diff -U0` and `git diff --numstat` output. PLAT-0003 checks two Commits.
- Before asking for review, the builder runs this code once on a real clone of Polyphony, outside CI, and puts the output in the notes: the ranges and totals of `bafd109` beside those of `git diff -U0`, and the same for the last 100 Commits, with every File that differs. More than one File in a hundred is a fault to fix, not to note.
- At trust boundary B1: `development/threat-model.md`.

## Out of scope
The text of the lines (CORE-0007). Pull requests that are not merged (open question 5).
