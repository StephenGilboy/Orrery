---
id: GIT-0002
context: git
epic: GIT
title: A Commit resolved as a Pull request
type: shell
wave: 3
branch: story/GIT-0002-commit-as-pull-request
model_tier: mid
paths:
  - crates/git/Cargo.toml
  - "crates/git/src/commits/**"
  - crates/git/tests/commits.rs
  - "crates/git/tests/data/**"
depends_on: [GIT-0003]
decisions: [D-08, D-14, D-22, D-35]
blocked_by_oq: []
acceptance:
  - "A Commit with one parent resolves to that parent as base, with two parents to the first, and with none returns NoParent"
  - "The subject feat(X): Sharper claims (#12) gives number 12 and title feat(X): Sharper claims; a subject with no number at its end gives none and keeps the whole subject as title"
  - "The body of #565 gives the sections Intent, What changed, Why, Security, Tests and Reviews, and a labelled line such as Decisions: or Not checked: stays in the section it sits in, with its continuation lines"
  - "The sections of any body, joined again, hold every line of it; a body in no known shape gives one section with the whole text, and an empty one gives none"
  - "The first-parent history from HEAD is listed newest first, 30 at a time, each with its id, title and number; a Repository with no Commit lists none"
  - "Searching that history for number 12 returns its Commit, the newest if two carry it, and a number that is not there returns UnknownPullRequest"
  - "A message that is not UTF-8 is read with replacement characters and never refused"
tasks:
  - "The base"
  - "The subject and the sections"
  - "History and search"
---

## Intent
A merged Commit already holds what a pull request was: its base, its number, its title and why it was made. Reading it there means no GitHub call and no credential.

## Interface
A section heading is a line that holds only one of the six names, in the template's order, each counted once. The next page of history starts after a given Commit.

## Notes
Before asking for review, the builder runs this code once on a real clone of Polyphony, outside CI, and puts the output in the notes: the title, number and sections of `bafd109`, and any of the last 100 titles with no number. The #565 body is copied from Polyphony's Commit `bafd109` with its `Co-Authored-By` trailer left out, since no address goes in this repository. A shallow clone's history ends where its Commits do.

## Out of scope
The Change set (GIT-0001).
