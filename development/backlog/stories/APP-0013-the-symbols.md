---
id: APP-0013
context: app
epic: APP
title: The symbols (after HUMAN-04)
type: shell
wave: 21
branch: story/APP-0013-the-symbols
model_tier: mid
paths:
  - "crates/app/src/strata/**"
  - "crates/app/src/symbols/**"
  - crates/app/src/lib.rs
  - "crates/app/examples/**"
  - "crates/app/tests/**"
depends_on: [APP-0012, SVC-0009]
decisions: [D-11, D-28, D-70, D-80, D-85, D-111, D-116, D-119, D-121, D-122]
blocked_by_oq: []
acceptance:
  - "claims_for_routed of #565, from an answer written by hand, is drawn on one floor with its sheets, its diamond, its funnel and its cubes, and with the lines between them; the image is compared with the stored one"
  - "Each of the six symbols of Zoom 1 is told from the others by its outline alone, seen from the front and at the angles the camera of slice 1a allows; the stored image shows them in one colour"
  - "Shown before, the funnel is there and the cube of the head is an outline at its place; shown after, the other way round; and nothing else moves"
  - "A step that was changed, added or removed has the look its Function has on the map of slice 1a, and a word beside it, so that no colour is needed to tell"
  - "Each name is written under its symbol, on two lines at most, and left out rather than laid over another; the whole text is in what a pointer resting on it shows"
  - "The number of calls that were left out is written at the edge of the floor, and pressing it lists them with their lines"
  - "A Function that can't be opened shows the reason in words, one sentence for each of CORE-0010's"
  - "A reader for the blind hears the steps in order, each with its symbol in words, its name and what happened to it"
tasks:
  - "The six shapes"
  - "Names, states and the count"
  - "The words for a reader"
---

## Intent
You can read what a Function does before you read a word: that it decides here, filters there and gives this back. And you see at a glance which of it the change touched.

## Interface
Draws the floors that SVC-0009 hands out. The look of states, the names and the words come from the map of slice 1a.

## Notes
**Open to change by Stephen's walk of #565 (HUMAN-04).** Don't start it before the Orchestrator has gone through his notes, FU-0088 and what he says about D-111. It is taste, so Stephen gets a picture before it is built. The window doesn't show it yet: the zoom, which leads there, is still a chunk. Until then it is seen in stored images and in a small example.

## Out of scope
The way into a Function and back (the chunk “The zoom”). The double-edged cube and the cylinder (Zoom 2).
