---
id: SVC-0002
context: service
epic: SVC
title: The Snapshot of a Commit
status: done
type: shell
wave: 3
branch: story/SVC-0002-snapshot
model_tier: mid
paths:
  - crates/service/Cargo.toml
  - "crates/service/src/snapshot/**"
  - crates/service/tests/snapshot.rs
  - crates/core/src/model/indexer.rs
  - crates/core/tests/model.rs
  - "crates/index/src/functions/**"
  - crates/index/src/deep_stack.rs
  - crates/index/tests/functions_rust.rs
  - crates/index/tests/functions_typescript.rs
  - "crates/store/src/file/**"
  - "crates/store/src/cache/**"
  - crates/store/src/state/file.rs
  - crates/store/src/state/mod.rs
  - crates/store/tests/cache.rs
depends_on: [GIT-0003, IDX-0001, IDX-0002, IDX-0003, STO-0001]
decisions: [D-03, D-12, D-13, D-44, D-45, D-46, D-65, D-66, D-67, D-77, D-79, D-84, D-87, D-88]
blocked_by_oq: []
acceptance:
  - "For the fixture Commit, the Snapshot's Packages, Files with their line counts, and Functions equal the lists written in the test"
  - "A Snapshot of the base parses the number of Files written in the test, and one of a head that changes one File parses exactly one"
  - "A second Snapshot of the same Commit equals the first, its binary and too-large Files included; it reads no blob but the manifests and parses none, also after every other blob is gone from the Repository"
  - "A File that no Indexer knows is in the Snapshot with its line count and no Functions; a binary File, one over the size limit, a link and a submodule have a line count of 0"
  - "Problems from the tree and the manifests are carried in the Snapshot, and parse errors with their count per File"
  - "When the cache can't be opened, read or written, the Snapshot is still complete and carries a problem that says so"
  - "A Commit whose tree or one of whose Files is missing returns MissingObject, and an unknown Commit returns UnknownCommit"
  - "The stage writes one log line with its duration and the numbers of Files read, parsed and served from the cache, each content once for each Indexer, however many paths it has"
  - "A File for which its Indexer has no answer is in the Snapshot with its lines, no Functions and a problem; nothing is stored for it, and the next Snapshot parses it"
  - "A File whose Functions are missing, because its Indexer had no answer or because they were too many, is named beside the Snapshot"
  - "A cache whose file another Orrery moved aside gives CacheUnavailable for every call and touches neither file"
  - "A Commit without Files gives the root Package and nothing else"
security:
  - "Given Functions and problems that take more than the limit in all, by a long path or by one blob at many, when the Snapshot is read, then the Files that no longer fit keep their lines, have no Functions and are named beside the Snapshot, and one problem counts them"
  - "Given manifests that take more than the limit in all, by their size, their number or their paths, when the Snapshot is read, then those nearest the root are read, and one problem counts the rest"
  - "Given a Repository, when its Snapshot is read, then nothing in its folder has changed, and no log line holds a path or a word of a File"
tasks:
  - "A parse without an answer, and a cache that was moved aside"
  - "Join the tree with the cache"
  - "Parse what is missing"
  - "Packages and problems"
  - "The log line"
  - "A cache that fails, limits and threads"
---

## Intent
Everything the app knows about one Commit is put together in one place from git, the Indexers and the cache. Only Files never seen before are parsed.

## Interface
In: an opened Repository, a Commit id and what opening the cache gave. Out: a `Snapshot`, the Files whose Functions are missing from it, and the numbers of the log line.

## Notes
This is where a second request for a stored blob is shown not to call the Indexer: count the calls through an Indexer written in the test. Polyphony has 3,566 Files and 26 MB, all read on the first open; one thread takes 7 s for them and four take 2 s, so it uses threads (D-88).

## Out of scope
The Diff and the Steps (SVC-0001).
