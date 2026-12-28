---
id: APP-0035
context: app
epic: APP
title: Calls to other code and where a call can end stand out
type: shell
wave: 27
branch: story/APP-0035-calls-and-ends-stand-out
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/look/**"
  - "crates/app/tests/**"
  - "crates/app/examples/**"
  - "crates/service/src/api/**"
  - "development/design/**"
depends_on: [APP-0034, CORE-0022]
decisions: [D-95, D-138, D-147, D-174, D-175, D-184, D-186]
blocked_by_oq: []
acceptance:
  - "On publishing of a built Pull request like #710, ready, bytesFor and signAndSwap have in this file under their names, publishPageIndex, gate and recordListed have somewhere else and the other blue, and the six checks have can end here"
  - "A step that holds one that can end the call has can end inside, a step that calls nothing has no words, and decisions, loops and list calls keep their shape and colour"
  - "The words stand under the name in the rows that D-147 leaves, go before the end of a name is cut, and are said to a reader and in the card whether or not they fit"
  - "Told without colour, by the words alone, the two kinds of calls differ, and the new blue has the contrast on the floor that D-138's colours have"
  - "The keys below the map say what the colours are, and only those that this Function has"
tasks:
  - "The words under the names"
  - "The second blue"
---

## Intent
At a glance you see where a Function hands work to other code, and at which points a call can go no further.

## Interface
What CORE-0021 and CORE-0022 say of a step, through the service's answer.

## Notes
Before the review, Stephen gets a picture of `publishing` and `readR2`. That is a question of taste and the building goes on.

## Out of scope
Where imported code is, by rule (1b). Claude's word on it (APP-0036).
