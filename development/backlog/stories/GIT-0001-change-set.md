---
id: GIT-0001
context: git
epic: GIT
title: The Change set between two Commits
type: shell
wave: 3
branch: story/GIT-0001-change-set
model_tier: mid
paths:
  - crates/git/Cargo.toml
  - "crates/git/src/changes/**"
  - crates/git/tests/changes.rs
depends_on: [GIT-0003]
decisions: [D-14, D-15, D-22, D-35, D-44, D-58]
blocked_by_oq: []
acceptance:
  - "A modified File's Hunks equal the old and new line ranges git gives, written in the test, with no context lines; one fixture inserts a block that starts and ends with the same line, where a plain diff places the Hunk elsewhere"
  - "An added File is one Hunk with every line added, and a deleted File one Hunk with every line removed"
  - "A renamed File is reported once, carrying both paths; a rename with no edit and a mode-only change are listed with no Hunks"
  - "A binary File, one over 2 MB, a changed link and a changed submodule are listed and flagged, with no Hunks"
  - "Added and removed totals per File equal the numbers written in the test"
  - "An unknown commit id returns UnknownCommit, and a shallow clone that lacks the base returns MissingObject"
  - "The result is the same whatever the Repository's config says about the diff algorithm or renames"
security:
  - "Given a Repository whose config and attributes name an external diff, a text conversion and a filter that would each write a marker file, when its Change set is read, then no marker exists and the Hunks are those of the stored bytes"
tasks:
  - "Files changed and renames"
  - "Hunks and totals"
  - "The security fixture"
---

## Intent
Everything the walkthrough shows starts from which lines differ. Hunks sit where git puts them, but for a rare File (D-58), and nothing is run to get them.

## Interface
In: an opened Repository and two Commit ids, any two. Out: a `ChangeSet`.

## Notes
- Git's default diff algorithm and its rename threshold of 50% are set in code, not read from config. gitoxide can take both from the Repository's config, so the seventh line matters.
- Use gitoxide's `diff_with_slider_heuristics`. Over 400 Commits of Polyphony, 6,784 File diffs, its plain Myers diff placed 844 of them elsewhere than git and this one 11; two Files differ in totals either way (D-58). Placement decides which Function a line belongs to.
- Opening with `isolated()` is not enough to keep the Repository's config off: tried with gitoxide 0.91.0, the default diff mode still started the Repository's filter process, and the algorithm was still read from its config. The conversion mode `ToGit` ran nothing. Set both in code.
- Write the expected ranges and numbers in the tests from real `git diff -U0` and `git diff --numstat` output. PLAT-0003 checks two Commits.
- Before asking for review, the builder runs this code once on a real clone of Polyphony, outside CI, and puts the output in the notes: the ranges and totals of `bafd109` beside those of `git diff -U0`, and the same for the last 100 Commits, with every File that differs. More than one File in a hundred is a fault to fix, not to note.
- At trust boundary B1: `development/threat-model.md`.

## Out of scope
The text of the lines (CORE-0007). Pull requests that are not merged (open question 5).
