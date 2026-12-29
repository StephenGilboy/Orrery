---
id: CORE-0022
context: core
epic: CORE
title: An explanation of a Function's steps
status: done
type: domain
wave: 27
branch: story/CORE-0022-an-explanation-of-a-function
model_tier: mid
paths:
  - "crates/core/src/inside/**"
  - "crates/core/src/walk/**"
  - "crates/core/src/lib.rs"
  - "crates/core/tests/**"
  - "GLOSSARY.md"
depends_on: [IDX-0008, CORE-0016]
decisions: [D-10, D-50, D-126, D-153, D-157, D-185, D-186, D-198, D-201]
blocked_by_oq: []
acceptance:
  - "An explanation is taken with 40 lines and 20 inputs, texts of 160, 100 and 60 characters, a call and a route of 8, and refused with one more of each, with an empty text, with nothing in it, no line, no input and no route, and with the same step or input twice, each with its own error and the number of the first that is wrong"
  - "A line whose name isn't that of its step in the first 100 characters is refused with that step's number, and nothing of the rest is taken"
  - "ends is refused at a step that isn't a decision with a way that ends the call, and holds at one without a name for its value"
  - "A call is refused at a step that calls nothing, at one whose Function Orrery knows by rule, in this Function or in this File, and for a Function that the version doesn't have, and one that is only imported can be named; a route is refused if one of its Functions isn't there, if this Function is in it, if one is in it twice, or if the name of one, or of this Function, stands as a word in the text of none before it, with the place of the first; the first of the route needs none before it"
  - "runTool, publishPage, asking and then publishing of #710, written by hand, are taken; without publishPage they are refused"
  - "Read again with a Function whose steps have other numbers, or in a version that lacks a Function which it names, the explanation says that it doesn't fit"
  - "An explanation is of the head if the head has the Function, and otherwise of the base; a stored one for the base doesn't fit if the head has it"
  - "The JSON of an explanation keeps all of it, and JSON that breaks a rule which needs no version is refused"
tasks:
  - "The type and its limits"
  - "Checked against the steps"
  - "Calls and the route"
---

## Intent
What Claude writes about the steps of a Function can only stand at the step it was written for, and what it says of calls names code that is there.

## Interface
`FunctionExplanation::new(draft, by, &Explained, &impl Functions)` and `fits(&Explained, &impl Functions) -> bool`. An `Explained` is the Function in the two Commits with its `ComparedInside`, and `Functions` is what the caller knows of the version.

## Notes
- `walk` and the Glossary are CORE-0017's too, so the two aren't built at the same time (D-41).
- The Glossary gets `Function explanation`: what the Narrator says of the steps of one Function, always labelled as generated.
- What D-185 leaves open is in D-201.
- The texts of the Functions of a route are handed in by the caller. The Core reads nothing.

## Out of scope
Storing it (STO-0006), the socket (SVC-0016).
