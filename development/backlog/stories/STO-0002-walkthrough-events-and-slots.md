---
id: STO-0002
context: store
epic: STO
title: Walkthrough events and the slot table
status: done
type: shell
wave: 3
branch: story/STO-0002-walkthrough-events-and-slots
model_tier: mid
paths:
  - crates/store/Cargo.toml
  - "crates/store/src/state/**"
  - "crates/store/src/file/**"
  - crates/store/src/cache/file.rs
  - crates/store/src/cache/mod.rs
  - crates/store/src/lib.rs
  - crates/store/tests/state.rs
  - "crates/store/tests/data/**"
depends_on: [CORE-0004, CORE-0005]
decisions: [D-25, D-32, D-49, D-50, D-52, D-61, D-65, D-66, D-79, D-82, D-84]
blocked_by_oq: []
acceptance:
  - "Events added for a Pull request come back in the same order, each with its time and an Opened with its StepContents, after the file is closed and reopened, and another Pull request's are not among them"
  - "A slot, once given to a child under a parent, is never changed by a later write; the same child under another parent has a slot of its own, and one under no parent is told apart from one under the root Package"
  - "After ten thousand Narrations of 4,000 characters over three Steps and ten thousand Marker moves, one Narration for each Step and one Marker move are left, every Opened is still there, and the file is under 1 MB"
  - "Deleting the cache file leaves this file byte-identical"
  - "A file with an older schema is migrated and keeps every event and every slot; the test starts from a stored version-1 file"
  - "A damaged file, an empty one too, is set aside with its journal under a name that no later one takes, and never deleted; a new one is started, and every open names the files that are set aside; one that is in use stays. One whose newer schema version can be read is refused and stays where it is"
  - "The last Repository, with its Pull request or alone, written to recent.json comes back after a restart, and a missing or damaged recent.json reads as none"
  - "An event that can no longer be read is passed over and counted, an Opened apart from the rest, and the others come back; a slot that can't be read makes the file a damaged one"
  - "Slots that disagree with the ones stored are refused, and none of that table is stored"
security:
  - "Given a link or anything else that is no file in place of the state file, its journal or recent.json, when it is opened, read or written, then what a link points at keeps its bytes and its mode"
  - "Given Narration in a row that can't be read, when the events are read, then no log line and no error holds a word of it"
  - "Given Narration and a Package path that hold quotes, a semicolon and a newline, when they are stored and read, then they come back unchanged and nothing else has changed"
tasks:
  - "The schema and migrations"
  - "Events, with the ones replaced taken out"
  - "Slots"
  - "recent.json"
---

## Intent
What you marked Understood and where the Packages sit are the two things a rebuild could not bring back. They live in a file that is migrated and never rebuilt.

## Interface
Events by Pull request, each kept until one with its subject replaces it (D-82); the slot table by parent and child (D-61), which is only ever added to; and `recent.json` beside the Repositories' folders.

## Notes
In slice 1a every slot is a Package's and has no parent. SQLite counts two NULLs in a unique key as different, so “no parent” is stored as a value and not as NULL. Parent and child are both in version 1 of the schema, stored as the ids of CORE-0005, the kind of thing included. Which events a new one replaces comes from CORE-0004; an Opened is never one of them. The time is handed in with the event, in milliseconds of UTC: the file is never rebuilt, so a time left out now could not be added later. A migration needs an older version to start from: the first schema is version 1, and version 2 adds the Repository's path, so that a person can tell the folders apart.

## Out of scope
Settings (D-48).
