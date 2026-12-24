---
id: GIT-0002
context: git
epic: GIT
title: A Commit resolved as a Pull request
status: done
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
decisions: [D-08, D-14, D-22, D-35, D-65, D-67, D-78]
blocked_by_oq: []
acceptance:
  - "A Commit with one parent resolves to that parent as base, with two parents to the first, and with none returns NoParent"
  - "The subject feat(X): Sharper claims (#12) gives number 12 and title feat(X): Sharper claims; a subject with no number at its end gives none and keeps the whole subject as title. The number is written as GitHub does, after a title and a space and with no leading zero. A subject of several lines is one line, as in git's own list, and a title over 1,000 characters is cut"
  - "The body of #565 gives the sections Intent, What changed, Why, Security, Tests and Reviews, and a labelled line such as Decisions: or Not checked: stays in the section it sits in, with its continuation lines"
  - "The sections of any body, joined again, hold every line of it, but for the white space after a heading; a body in no known shape gives one section with the whole text, and an empty one or one of blank lines gives none"
  - "The first-parent history from HEAD is listed newest first, 30 at a time, each with its id, title and number; a Repository with no Commit lists none. A shallow clone's history ends where its Commits do, and a parent that is missing anywhere else returns MissingObject"
  - "Searching that history for number 12 returns its Commit, the newest if two carry it, and a number that is not there returns UnknownPullRequest"
  - "A message that is not UTF-8 is read with replacement characters and never refused"
security:
  - "Given a Repository whose HEAD is kept in another format or makes no sense, when its history is listed, then CannotReadHead says so in our own words, and never an empty list"
  - "Given a history made to be long or its messages huge, when it is listed or searched, then TooManyBytes comes back before more is read, and no title has over 1,000 characters"
  - "Given any bytes as a Commit, when it is read as a Pull request, then an answer or an error comes back and nothing panics"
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
Before asking for review, the builder runs this code once on a real clone of Polyphony, outside CI, and puts the output in the notes: the title, number and sections of `bafd109`, and any of the last 100 titles with no number. The #565 body is copied from Polyphony's Commit `bafd109` with its `Co-Authored-By` trailer left out, since no address goes in this repository.

## Out of scope
The Diff (GIT-0001).
