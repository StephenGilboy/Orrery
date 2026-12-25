---
id: CORE-0004
context: core
epic: CORE
title: Walkthrough state
status: done
type: domain
wave: 2
branch: story/CORE-0004-walkthrough-state
model_tier: mid
paths:
  - "crates/core/src/walk/**"
  - crates/core/src/steps/number.rs
  - crates/core/tests/walk.rs
depends_on: [CORE-0001]
decisions: [D-10, D-20, D-49, D-50, D-65, D-66, D-82]
blocked_by_oq: []
acceptance:
  - "Folding Opened with three Steps, Marker moved to 2 and Understood 1 gives the Marker on Step 2 and progress 1 of 3; with Opened alone the Marker is on Step 1 and progress is 0 of 3"
  - "Any command for a Step that does not exist returns UnknownStep and changes nothing"
  - "Understood twice equals once, and clearing it removes it"
  - "Narration over 4,000 characters is refused, and so is Narration that is empty or only blanks; accepted Narration records who wrote it, cut to 100 characters and with control characters left out, or that it has no name where nothing is left of it, and always carries the generated flag"
  - "A second Narration for a Step takes the place of the first, the same one twice leaves the same state as once, and either leaves the Marker and the Understood marks as they were"
  - "A second Opened that adds a Step before Step 2 keeps the mark and the Narration on the Step that had them, now Step 3; a second Opened whose Step has the same key and other Hunks clears both, and a third with the old Hunks does not bring them back; the Marker stays on its Step in each case, and goes to Step 1 if its Step is gone"
  - "Dropping the events that later ones replace gives the same state as keeping them all, for any generated list"
  - "Folding the same events twice gives equal states, for any generated list"
  - "An event for a Step that is not there, or before the first Opened, never fails the fold and never gives a mark or a Narration; a Marker move to a Step that is not there puts the Marker on Step 1"
  - "The same keys in the same order with the same StepContents are told to be the Steps that are open; another key, order or content is not"
  - "The JSON of each kind of event is as written in the test, and JSON that breaks a rule is refused"
tasks:
  - "Events and state"
  - "Commands that check and give events"
  - "Which events a new one replaces"
---

## Intent
Where you are, what you have marked and what was explained can be stored, replayed and never argued about. The Marker, Understood and Narration are one small set of rules in one place.

## Interface
Events, each with the time it was given: Opened (for each Step in order, its key and its `StepContents`), Marker moved, Understood set, Understood cleared, Narration set (key, text, who). A command names its Step by a `StepNumber` and gives either one event or a refusal. Each event but an Opened has a subject, with one text form, and replaces the earlier events of that subject (D-82). A character is one Unicode scalar value.

## Notes
The Core reads no clock, so the caller hands the time in with each command. The time is kept in the event and is no part of the state. An Opened is never replaced by a later one (D-50): without the ones in between, a mark that was cleared would come back. Who may send which command is not decided here: SVC-0004 keeps Understood away from the Narrator.

## Out of scope
Storing the events (STO-0002). A Walkthrough over a Path (milestone 4).
