---
id: CORE-0001
context: core
epic: CORE
title: The model and the Indexer trait
status: done
type: domain
wave: 1
branch: story/CORE-0001-model
model_tier: mid
paths:
  - crates/core/Cargo.toml
  - "crates/core/src/model/**"
  - crates/core/tests/model.rs
depends_on: [PLAT-0001]
decisions: [D-10, D-12, D-17, D-24, D-44, D-45, D-46, D-49, D-53, D-65, D-66]
blocked_by_oq: []
acceptance:
  - "RepoPath refuses an empty path, an absolute path, any .. or . segment, an empty segment and a zero byte"
  - "LineRange refuses an end before its start and a line 0; lines are 1-based and inclusive, so 1 to 3 overlaps 3 to 5 and does not overlap 4 to 5"
  - "A Hunk with neither range is refused, and so is a FileChange with Hunks that is binary, too large, a link or a submodule; so are Hunks that overlap, touch, go backwards or whose two sides disagree, an added File with an old range, a deleted one with a new range, and a rename whose old path is the same"
  - "The line count of a File is 0 for no bytes, 2 for a, newline, b, and 2 for a, newline, b, newline; a zero byte in the first 8,000 makes it binary, with a count of 0, and one after them does not; 2,000,000 bytes are not too large and 2,000,001 are"
  - "The Package of a File is the deepest one whose root contains it: with roots a and a/b, a/b/x.rs is in a/b, a/bc/x.rs is in a, and x.rs is in the root"
  - "A cache entry read back at two paths gives FunctionIds with those two paths and the same names and ranges"
  - "Every type survives a round trip through JSON unchanged, for any generated value, and JSON that breaks a rule of its type is refused"
  - "An Indexer written in the test is called through the trait, gives a tag for the paths it knows and none for the others; a binary File at a path it knows comes back as binary with no Functions, and a refused Function is left out and counted as an error"
  - "A Diff refuses two FileChanges at one path and a File of the base used twice; a Snapshot refuses two Files at one path, two Functions with one id and a Function whose File it lacks; two Packages at one path are refused"
  - "A FunctionChange that is added has no removed lines and one that is removed no added ones, and either may have no line at all; any other has at least one"
  - "An attribute above a doc comment is no part of the Function, and a line that a doc comment shares with the code counts as code"
  - "A Function that lies outside its File's lines is refused by a Snapshot and left out of a ParsedFile, and one with neither signature nor body is refused"
  - "StepContents refuses to hold nothing, a File twice, or a Hunk twice; it takes only some of a File's Hunks, and gives equal values for any order"
  - "The JSON of a StepKey, a StepContents and a PullRequestId equals the text written in the test"
tasks:
  - "The ids and ranges"
  - "The File, Hunk and Function types"
  - "Snapshot, Package and the shared functions"
  - "The trait"
---

## Intent
Every crate exchanges the same checked types, so stories built side by side agree on what they hand over. A value that can't be right can't be made.

## Interface
As the approved plan has it (D-66):

- `CommitId`, `BlobId`, `RepoPath`, `PullRequestId` (base and head), `LineNumber`, `LineCount`, `LineRange`.
- `Content`: text, binary, too large, a link or a submodule. The Core decides which of the first three from the bytes or the size. `FileEntry`: path, blob, content, line count.
- `Hunk`: an old range, a new range, or both. `FileChange`: path, status (added, deleted, modified, or renamed with its old path), content, Hunks; lines added and removed are counted from the Hunks. `Diff`: base, head, FileChanges, problems.
- `FunctionId`: path and qualified name. `FunctionLines`: doc, signature and body range. `Function`: id, lines, test flag.
- `ParsedFile`: the cache entry of D-45, made from the bytes, the Functions found and the error count by `ParsedFile::read`. `IndexerTag`: name and version.
- `Package`: root, name, and whether it is a crate, an npm package or the root. `Packages` always holds the root and says which Package a File is in. `Snapshot`: Commit, Packages, FileEntries, Functions, problems.
- `Kind`. `FunctionChange`: id, what happened, test flag, lines added and removed.
- `StepKey`, and `StepContents`: for each File of a Step its path, its old path and its Hunks' ranges, in a fixed order (D-49).
- `Problem`: what, where and a count.
- `Indexer`, a trait: a tag from a path, or none; a `ParsedFile` from a path and its bytes. It can't fail.

## Notes
The path alone tells an Indexer the language (D-45). The listing of a Commit gives a File's path and blob, and whether it is a link or a submodule. Whether it is text, binary or too large, and its line count, come from its `ParsedFile`, and SVC-0002 puts the two together.

## Out of scope
Kinds, Function changes, Steps and the layout: each has its own story.
