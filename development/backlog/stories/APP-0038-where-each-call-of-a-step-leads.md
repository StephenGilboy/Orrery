---
id: APP-0038
context: app
epic: APP
title: Where each call of a step leads
type: shell
wave: 31
branch: story/APP-0038-where-each-call-of-a-step-leads
model_tier: mid
paths:
  - "crates/app/src/follow/**"
  - "crates/app/src/zoom/**"
  - "crates/app/tests/**"
depends_on: [IDX-0010, APP-0036]
decisions: [D-186, D-198, D-203, D-213]
blocked_by_oq: []
acceptance:
  - "The card of a step with several calls names each that is known with where it leads, such as next_page, in this file, and counts the others in one row"
  - "On the map a step with several calls, or an operator with a call in it, has the words and the blue of its calls only if all of them have the same answer, and is a call otherwise"
  - "A step with more calls than the card has room for says how many more there are"
  - "A reader hears the same as the card says"
tasks:
  - "The rows of the card"
  - "The words and the blue of a step whose calls agree"
---

## Intent
At a step that calls several things you see which of them are code of this file, and never read more certainty than there is.

## Interface
`Call::called` of IDX-0010.

## Notes
- In #710, #565 and #538 about half of the 54 steps with several calls have at least one that is known, and none has calls that all agree, since most mix a name with methods. So the card gains most and the map little.
- D-203 has the words for several calls today, and what gives way without room.

## Out of scope
Showing the code of what is called (APP-0022).
