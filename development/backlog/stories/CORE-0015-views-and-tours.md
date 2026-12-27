---
id: CORE-0015
context: core
epic: CORE
title: Views and Tours
status: done
type: domain
wave: 17
branch: story/CORE-0015-views-and-tours
model_tier: mid
paths:
  - "crates/core/src/walk/**"
  - "crates/core/src/map/id.rs"
  - "crates/core/src/model/ids.rs"
  - "crates/core/src/model/mod.rs"
  - "crates/core/tests/**"
  - "crates/service/src/api/commands/**"
  - "crates/service/src/api/queries/source.rs"
  - "crates/service/src/api/queries/mod.rs"
  - "crates/service/tests/commands.rs"
  - "crates/service/src/socket/reply.rs"
  - "GLOSSARY.md"
depends_on: [CORE-0004]
decisions: [D-20, D-61, D-66, D-82, D-139, D-140, D-142]
blocked_by_oq: []
acceptance:
  - "A Tour of 1 and of 20 Views is taken; one of none or 21 is refused, and so are words of 301 characters, words of only blanks, 9 things lit up, one thing lit up twice, and 41 characters or only blanks for one, each with its own error and at the length as counted in characters"
  - "A place is the System, a group, a File, a Function or a step by its id, and its text form reads back as the same place; a text that is none is refused, and so are a Package of Strata and a step of anything but a Function"
  - "Setting a Tour adds one event; the newest counts; the same one twice leaves the same state as once; and neither the Marker, Understood nor a Narration changes; opening the Pull request again with other Steps keeps the Tour"
  - "Events with a Tour among them replay to the same state in any run, and a stored Walkthrough without one reads as before"
  - "A Tour has its writer's name, if they gave one that can be seen, and is marked as generated, always"
  - "Until SVC-0011 the service refuses to set a Tour, and stores and changes nothing"
tasks:
  - "Places and Views"
  - "The Tour in the Walkthrough"
---

## Intent
What Claude shows on the map has a form with limits, so that a Tour can be kept and trusted to be no more than words and places.

## Interface
Types beside `Narration` in `core::walk`, a command `SetTour` and its event.

## Notes
The service names every command in one `match`, so it has to know the new one to compile; it refuses it until SVC-0011. Whether a place exists isn't known here: SVC-0011 checks it against the open Pull request. The id of a step is CORE-0012's, which may come later than this story, so a place in a Function holds the Function's id and a path of numbers. CORE-0012 says what each number counts (FU-0110). The text of a place and the JSON of a Tour are in D-142.

## Out of scope
Showing it (APP-0024). Storing it (STO-0003).
