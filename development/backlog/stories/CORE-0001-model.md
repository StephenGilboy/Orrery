---
id: CORE-0001
context: core
epic: CORE
title: The model and the Indexer trait
type: domain
wave: 1
branch: story/CORE-0001-model
model_tier: mid
paths:
  - crates/core/Cargo.toml
  - "crates/core/src/model/**"
  - crates/core/tests/model.rs
depends_on: [PLAT-0001]
decisions: [D-10, D-12, D-17, D-24, D-44, D-45, D-46, D-49, D-53, D-65]
blocked_by_oq: []
acceptance:
  - "RepoPath refuses an empty path, an absolute path and any .. segment"
  - "LineRange refuses an end before its start and a line 0; lines are 1-based and inclusive, so 1 to 3 overlaps 3 to 5 and does not overlap 4 to 5"
  - "A Hunk with neither range is refused, and so is a FileChange with Hunks that is binary, too large, a link or a submodule"
  - "The line count of a File is 0 for no bytes, 2 for a, newline, b, and 2 for a, newline, b, newline; a zero byte in the first 8,000 makes it binary, with a count of 0, and one after them does not"
  - "The Package of a File is the deepest one whose root contains it: with roots a and a/b, a/b/x.rs is in a/b, a/bc/x.rs is in a, and x.rs is in the root"
  - "A cache entry read back at two paths gives FunctionIds with those two paths and the same names and ranges"
  - "Every type survives a round trip through JSON unchanged, for any generated value"
  - "An Indexer written in the test is called through the trait, gives a tag for the paths it knows and none for the others"
tasks:
  - "The ids and ranges"
  - "The File, Hunk and Function types"
  - "Snapshot, Package and the shared functions"
  - "The trait"
---

## Intent
Every crate exchanges the same checked types, so stories built side by side agree on what they hand over. A value that can't be right can't be made.

## Interface
A starting point, not a contract:

- `CommitId`, `BlobId`, `RepoPath`, `LineRange`, `PullRequestId` (base and head).
- `FileEntry`: path, blob, line count, and whether it is text, binary, too large, a link or a submodule.
- `Hunk`: an old range, a new range, or both. `FileChange`: path, old path, status (added, deleted, modified, renamed), the same flag as `FileEntry`, Hunks, lines added and removed. `Diff`: base, head, FileChanges, problems.
- `FunctionId`: path and qualified name. `Function`: id, doc range, signature range, body range, test flag. At least one of signature and body is there.
- `ParsedFile`: the cache entry of D-45, text, binary or too large included. `IndexerTag`: name and version.
- `Package`: root path, name, and whether it is a Rust package, an npm package or the root. `Snapshot`: Commit, Packages, FileEntries, Functions, problems.
- `Kind`. `FunctionChange`: id, what happened, test flag, lines added and removed.
- `StepKey`, and `StepContents`: for each File of a Step its path, its old path and its Hunks' ranges, in a fixed order (D-49).
- `Problem`: what, where and a count.
- `Indexer`, a trait: a tag from a path, or none; a `ParsedFile` from a path and its bytes.

## Notes
The path alone tells an Indexer the language (D-45). The listing of a Commit gives a File's path and blob, and whether it is a link or a submodule. Whether it is text, binary or too large, and its line count, come from its `ParsedFile`, and SVC-0002 puts the two together.

## Out of scope
Kinds, Function changes, Steps and the layout: each has its own story.
