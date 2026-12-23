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
decisions: [D-14, D-15, D-22, D-35, D-44]
blocked_by_oq: []
acceptance:
  - "The modified File's Hunks equal the old and new line ranges written in the test, with no context lines"
  - "An added File is one Hunk with every line added, and a deleted File one Hunk with every line removed"
  - "A renamed File is reported once, carrying both paths; a rename with no edit and a mode-only change are listed with no Hunks"
  - "A binary File and one over 2 MB are listed and flagged, with no Hunks"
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
Everything the walkthrough shows starts from which lines differ. The numbers match what git reports, and nothing is run to get them.

## Interface
In: an opened Repository and two Commit ids, any two. Out: a `ChangeSet`.

## Notes
- Git's default diff algorithm and its rename threshold of 50% are set in code, not read from config. gitoxide can take both from the Repository's config, so the seventh line matters.
- Whether gitoxide's Myers diff gives the same totals as git on every File is not known. Write the expected numbers in the tests from real `git diff --numstat` output. PLAT-0003 checks two Commits.
- Before asking for review, the builder runs this code once on a real clone of Polyphony, outside CI, and puts the output in the notes: the totals of `bafd109` beside `git diff --numstat`, and the same for the last 100 Commits, with every one that differs.
- At trust boundary B1: `development/threat-model.md`.

## Out of scope
The text of the lines (CORE-0007). Pull requests that are not merged (open question 5).
