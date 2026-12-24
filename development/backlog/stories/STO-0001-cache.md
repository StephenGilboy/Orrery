---
id: STO-0001
context: store
epic: STO
title: The cache keyed by blob
status: done
type: shell
wave: 2
branch: story/STO-0001-cache
model_tier: mid
paths:
  - crates/store/Cargo.toml
  - "crates/store/src/cache/**"
  - crates/store/tests/cache.rs
depends_on: [CORE-0001]
decisions: [D-13, D-32, D-45, D-52, D-66, D-79]
blocked_by_oq: []
acceptance:
  - "An entry stored for a blob id and a tag comes back identical: text, binary or too large, its line count, its error count and its Functions; one that can no longer be read is a miss, and storing it again mends it"
  - "The same blob under another tag, or another version of the same tag, is a miss"
  - "When an entry of a new version is stored, the one of the old version is gone"
  - "Closing and reopening the cache keeps everything"
  - "A truncated or damaged cache file, one with another schema version, or one that is no cache, is moved aside to cache.old.sqlite on open, in place of an earlier one there, and an empty cache takes its place, and one log line says so and why; one that is in use or can't be read returns CacheUnavailable and stays where it is"
  - "Two that open one outdated cache at once both get the new one, and it is moved aside once"
  - "A cache folder that can't be written returns CacheUnavailable, naming the folder: from open when a file has to be made or moved, and otherwise from the put, of which nothing is stored"
  - "The cache file is made in the folder it is given, readable by its owner only, and nowhere else"
security:
  - "Given a Function whose name holds a quote, a semicolon and a newline, when it is stored and read, then it comes back unchanged and no other entry has changed"
  - "Given a link or anything else that is no file in place of the cache file, when the cache is opened, then it is not opened, and what a link points at keeps its bytes and its mode"
  - "Given a folder whose name holds a newline, when a cache in it is moved aside, then the log has one line"
tasks:
  - "The schema and its version"
  - "Reading and writing entries"
  - "Rebuilding"
---

## Intent
A File is parsed once, ever. Base and head share everything that did not change, so opening the next Pull request costs only what is new.

## Interface
`Cache::open` with the folder, which is there already. `get` and `put` a `ParsedFile` by `CacheKey`, which is a blob id and an `IndexerTag`, many in one transaction: a first open stores thousands. What `get` doesn't give back is a miss. The one error is `CacheUnavailable`, with the folder and the reason.

## Notes
A SQLite file of its own (D-32), so it can be deleted at any time without losing anything you did. That a hit saves a call to the Indexer is proved in SVC-0002, which makes that call.

## Out of scope
What you marked (STO-0002).
