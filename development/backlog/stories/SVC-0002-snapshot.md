---
id: SVC-0002
context: service
epic: SVC
title: The Snapshot of a Commit
type: shell
wave: 3
branch: story/SVC-0002-snapshot
model_tier: mid
paths:
  - crates/service/Cargo.toml
  - "crates/service/src/snapshot/**"
  - crates/service/tests/snapshot.rs
depends_on: [GIT-0003, IDX-0001, IDX-0002, IDX-0003, STO-0001]
decisions: [D-03, D-12, D-13, D-44, D-45, D-46, D-65]
blocked_by_oq: []
acceptance:
  - "For the fixture Commit, the Snapshot's Packages, Files with their line counts, and Functions equal the lists written in the test"
  - "A Snapshot of the base parses the number of Files written in the test, and one of a head that changes one File parses exactly one"
  - "A second Snapshot of the same Commit equals the first, its binary and too-large Files included; it reads no blob but the manifests and parses none"
  - "A File that no Indexer knows is in the Snapshot with its line count and no Functions; a binary File, one over the size limit, a link and a submodule have a line count of 0"
  - "Problems from the tree and the manifests are carried in the Snapshot, and parse errors with their count per File"
  - "When the cache can't be written, the Snapshot is still complete and carries a problem that says so"
  - "A Commit whose tree lacks an object returns MissingObject"
  - "The stage writes one log line with its duration and the numbers of Files read, parsed and served from the cache"
tasks:
  - "Join the tree with the cache"
  - "Parse what is missing"
  - "Packages and problems"
  - "The log line"
---

## Intent
Everything the app knows about one Commit is put together in one place from git, the Indexers and the cache. Only Files never seen before are parsed.

## Interface
In: an opened Repository, a Commit id and the cache. Out: a `Snapshot` and the numbers of the log line.

## Notes
This is where a second request for a stored blob is shown not to call the Indexer: count the calls through an Indexer written in the test. Polyphony has 3,566 Files and 26 MB, all read on the first open; whether that needs threads is the builder's finding.

## Out of scope
The Diff and the Steps (SVC-0001).
