---
id: APP-0035
context: app
epic: APP
title: Calls to other code and where a call can end stand out
status: done
type: shell
wave: 27
branch: story/APP-0035-calls-and-ends-stand-out
model_tier: mid
paths:
  - "crates/app/src/zoom/**"
  - "crates/app/src/look/**"
  - "crates/app/src/follow/**"
  - "crates/app/tests/**"
  - "crates/app/examples/**"
  - "development/design/**"
depends_on: [APP-0034, IDX-0008]
decisions: [D-95, D-138, D-147, D-174, D-175, D-184, D-186, D-198, D-203]
blocked_by_oq: []
acceptance:
  - "On publishing of a built Pull request like #710, where that has room under their names ready, bytesFor and signAndSwap have in this file, publishPageIndex has imported, and gate and recordListed have a call, the last three have the other blue, the card of the last two says that Orrery doesn't know where the code is, and the six checks have the sign of an end, and can end here where that has room"
  - "A step that holds one that can end the call has the ring and can end inside, a step that calls nothing has no words, and decisions, loops and list calls keep their shape and colour"
  - "The words stand under the name in the rows that D-147 leaves, go before a word of a name is broken or its end cut, first where the call leads and then the end, never cost another part its name, and are said to a reader and in the card whether or not they fit"
  - "Told without colour, by the words alone, the two kinds of calls differ, and the new blue has the contrast on the floor that D-138's colours have, at least 3 to 1 on a Function's floor"
  - "The keys below the map say what the colours and the two signs are, in the words of D-203, and only those that the shown version of this Function has, as long as there is room, and none if it calls nothing"
  - "A step that the shown version lacks has none of the words, and a cube whose call has no answer looks as today"
tasks:
  - "The words under the names"
  - "The second blue"
---

## Intent
At a glance you see where a Function hands work to other code, and at which points a call can go no further.

## Interface
What CORE-0021 and IDX-0008 say of a step, through the service's answer.

## Notes
It changes the same files as APP-0032 and SVC-0015, so none of them is built beside it (D-41).

Before the review, Stephen gets a picture of `publishing` and `readR2`. That is a question of taste and the building goes on.

## Out of scope
Where imported code is, by rule (1b). Claude's word on it (APP-0036).
