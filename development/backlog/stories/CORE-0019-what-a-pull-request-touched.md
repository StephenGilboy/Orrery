---
id: CORE-0019
context: core
epic: CORE
title: What a Pull request touched
status: done
type: domain
wave: 24
branch: story/CORE-0019-what-a-pull-request-touched
model_tier: mid
paths:
  - "crates/core/src/touched/**"
  - "crates/core/src/lib.rs"
  - "crates/core/tests/touched.rs"
  - "crates/core/tests/touched/**"
depends_on: [CORE-0003]
decisions: [D-10, D-11, D-16, D-26, D-44, D-46, D-47, D-75, D-181, D-187]
blocked_by_oq: []
acceptance:
  - "A written Pull request like #710 gives the folders in order, in each the Packages that were touched and then the names of the others, and (root) last; each Package has the name of its folder, and that of its manifest if it is another"
  - "In a Package stand its changed Files of code in the order of their paths, each with its Function changes in the order of the diff, and then those of tests and documents, by Step and without Functions"
  - "Each File, and each Function change of a File of code, is there exactly once, with its Step, what happened and its lines, and the lines of a Package, and of what it has of each Step, are the sum of those of their Files"
  - "A Package that only one Commit has says which; a File that moved from one Package to another stands in the one of the head, with its old path"
  - "A Package that a File of the Diff was in and isn't any more, and one that only one Commit has without a changed File in it, are touched; (root) is always there, with no Files if nothing in it changed"
  - "A File and a Function have the id that the diff and the World have for them, also a Function removed from a renamed File"
  - "A Repository without a workspace gives (root) alone and nothing that wasn't touched; one with a single Package beside the root, which wasn't touched, names it"
  - "A Diff and Steps of two different Pull requests are refused, and so is a Snapshot of another Commit"
  - "For any generated pair of Snapshots with their Diff and Steps, the lines of all Files add up to those of the Diff"
  - "With 10,000 Files and 100,000 Functions the time grows no faster than n log n"
tasks:
  - "Packages under their folders"
  - "Files, Functions, tests and documents"
---

## Intent
You see every Package of the Repository and which ones a Pull request touched, down to the Function, in the names that the code has.

## Interface
```rust
pub fn touched(base: &Snapshot, head: &Snapshot, diff: &Diff, steps: &Steps) -> Result<Touched, TouchedError>;

Touched         { folders: Vec<Folder>, root: TouchedPackage }
Folder          { path: Option<RepoPath>, touched: Vec<TouchedPackage>, others: Vec<PackageName> }
PackageName     { root: PackageRoot, folder: String, manifest: Option<String> }
TouchedPackage  { name: PackageName, presence: Presence, lines: ChangedLines, steps: Vec<StepFiles>, moved_out: Vec<RepoPath> }
StepFiles       { step: StepNumber, kind: Kind, lines: ChangedLines, files: Vec<TouchedFile> }
TouchedFile     { id: BlockId, path: RepoPath, in_package: String, status: FileStatus, lines: ChangedLines, functions: Vec<TouchedFunction> }
TouchedFunction { id: BlockId, change: FunctionChange }
ChangedLines    { added: LineCount, removed: LineCount }
```
A tree of plain values. It knows nothing of rows, of what is open, or of the limits on what is shown; those are the window's. An error only for a Diff, Snapshots and Steps that aren't of one Pull request.

## Notes
- The World can't give this: a group with one Package in it doesn't have that Package's name, and a File of tests is on it only by its place.
- A Step has its Files with their Function changes (`ChangedFile`), so nothing is matched again.
- A Pull request without a changed File has no Steps and doesn't open, so there is no empty list.
- Not at the same time as CORE-0020 if both are to change `crates/core/src/lib.rs` (D-41); that story shouldn't need to.

## Out of scope
What a new Function comes from (CORE-0020). How the list looks and what is open (APP-0031).
