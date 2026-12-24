---
id: STO-0001
context: store
epic: STO
title: The cache keyed by blob
type: shell
wave: 2
branch: story/STO-0001-cache
model_tier: mid
paths:
  - crates/store/Cargo.toml
  - "crates/store/src/cache/**"
  - crates/store/tests/cache.rs
depends_on: [CORE-0001]
decisions: [D-13, D-32, D-45, D-52]
blocked_by_oq: []
acceptance:
  - "An entry stored for a blob id and a tag comes back identical: text, binary or too large, its line count, its error count and its Functions"
  - "The same blob under another tag, or another version of the same tag, is a miss"
  - "When an entry of a new version is stored, the one of the old version is gone"
  - "Closing and reopening the cache keeps everything"
  - "A truncated cache file, or one with an older schema version, is moved aside on open and an empty cache takes its place, and one log line says so"
  - "A cache folder that can't be written returns CacheUnavailable, naming the folder"
  - "The cache file is made in the folder it is given, readable by its owner only, and nowhere else"
security:
  - "Given a Function whose name holds a quote, a semicolon and a newline, when it is stored and read, then it comes back unchanged and no other entry has changed"
tasks:
  - "The schema and its version"
  - "Reading and writing entries"
  - "Rebuilding"
---

## Intent
A File is parsed once, ever. Base and head share everything that did not change, so opening the next Pull request costs only what is new.

## Interface
Get and put a `ParsedFile` by blob id and `IndexerTag`, many in one transaction: a first open stores thousands.

## Notes
A SQLite file of its own (D-32), so it can be deleted at any time without losing anything you did. That a hit saves a call to the Indexer is proved in SVC-0002, which makes that call.

## Out of scope
What you marked (STO-0002).
