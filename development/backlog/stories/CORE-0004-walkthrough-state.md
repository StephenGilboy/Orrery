---
id: CORE-0004
context: core
epic: CORE
title: Walkthrough state
type: domain
wave: 2
branch: story/CORE-0004-walkthrough-state
model_tier: mid
paths:
  - "crates/core/src/walk/**"
  - crates/core/tests/walk.rs
depends_on: [CORE-0001]
decisions: [D-10, D-20, D-49, D-50]
blocked_by_oq: []
acceptance:
  - "Folding Opened with three Steps, Marker moved to 2 and Understood 1 gives the Marker on Step 2 and progress 1 of 3; with Opened alone the Marker is on Step 1 and progress is 0 of 3"
  - "Any command for a Step that does not exist returns UnknownStep and changes nothing"
  - "Understood twice equals once, and clearing it removes it"
  - "Narration over 4,000 characters is refused, and so is empty Narration; accepted Narration records who wrote it and always carries the generated flag"
  - "A second Narration for a Step takes the place of the first, the same one twice leaves the same state as once, and either leaves the Marker and the Understood marks as they were"
  - "A second Opened that adds a Step before Step 2 keeps the mark on the Step that had it, now Step 3"
  - "Dropping the events that later ones replace gives the same state as keeping them all, for any generated list"
  - "Folding the same events twice gives equal states, for any generated list"
tasks:
  - "Events and state"
  - "Commands that check and give events"
  - "Which events a new one replaces"
---

## Intent
Where you are, what you have marked and what was explained can be stored, replayed and never argued about. The Marker, Understood and Narration are one small set of rules in one place.

## Interface
Events: Opened (the Step keys in order), Marker moved, Understood set, Understood cleared, Narration set (key, text, who). A command gives either one event or a refusal. A character is one Unicode scalar value.

## Notes
Who may send which command is not decided here: SVC-0004 keeps Understood away from the Narrator.

## Out of scope
Storing the events (STO-0002). A Walkthrough over a Path (milestone 4).
