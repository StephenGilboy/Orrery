---
id: GIT-0003
context: git
epic: GIT
title: Opening a Repository, trees, blobs and short ids
type: shell
wave: 2
branch: story/GIT-0003-trees-and-blobs
model_tier: mid
paths:
  - crates/git/Cargo.toml
  - "crates/git/src/repo/**"
  - "crates/git/src/fixtures/**"
  - crates/git/tests/repo.rs
depends_on: [CORE-0001]
decisions: [D-14, D-22, D-35, D-41, D-44, D-65]
blocked_by_oq: []
acceptance:
  - "The tree of a Commit lists every File with its path and blob id, equal to the list written in the test; a submodule and a symbolic link are listed, flagged and never followed"
  - "Reading a blob returns its bytes; one over 2 MB comes back as too large, with its size, and is not read further"
  - "A short id of four or more characters resolves to its Commit; an ambiguous one returns AmbiguousId with the candidates, an unknown one UnknownCommit, and one under four TooShort"
  - "A folder that is not a checkout returns NotARepository, a bare repository included; a linked worktree opens"
  - "An object missing from a shallow clone returns MissingObject, naming it"
  - "After every call of this story, the files of the Repository and of its .git folder are byte-identical to before"
security:
  - "Given a tree entry whose path would leave the Repository or is not UTF-8, when the tree is listed, then that entry is refused and named as a problem and the rest are returned"
  - "Given a Repository whose config, attributes and hooks would each write a marker file, when it is opened, listed and read, then no marker exists"
tasks:
  - "The fixture builder"
  - "Opening with the Repository's own config held off"
  - "Trees and blobs"
  - "Short ids"
---

## Intent
The Snapshot, the diff and the source view all read through this. It opens a checkout that somebody else wrote and takes from it only bytes.

## Interface
The fixture builder writes any Commits a test describes: Files with modes and bytes, parents, messages, and raw files in `.git`. GIT-0001, GIT-0002 and the service's tests use it as it is.

## Notes
- This comes before GIT-0001 and GIT-0002, which open a Repository through it (D-40).
- gitoxide reads a Repository's config when it opens one. That it can be kept from acting on it is what the last line tests. Opening with the options `isolated()` is not enough: tried with gitoxide 0.91.0 on Dec 23, 2026, its default diff mode still started a filter the Repository's config named. Blobs are read from the object store as stored, with no conversion.
- The rule for binary is CORE-0001's.
- An ambiguous id is easiest to get in a test by asking for ids of blobs and Commits until two share four characters.
- At trust boundary B1: `development/threat-model.md`.

## Out of scope
The Diff (GIT-0001). Titles and history (GIT-0002).
