---
id: CORE-0022
context: core
epic: CORE
title: An explanation of a Function's steps
type: domain
wave: 26
branch: story/CORE-0022-an-explanation-of-a-function
model_tier: mid
paths:
  - "crates/core/src/inside/**"
  - "crates/core/src/walk/**"
  - "crates/core/src/lib.rs"
  - "crates/core/tests/**"
  - "GLOSSARY.md"
depends_on: [CORE-0021, CORE-0016]
decisions: [D-10, D-50, D-126, D-153, D-157, D-185, D-186]
blocked_by_oq: []
acceptance:
  - "An explanation is taken with 40 lines and 20 inputs, texts of 160, 100 and 60 characters, a call and a route of 8, and refused with one more of each, with an empty text, and with the same step or input twice, each with its own error and the number of the first that is wrong"
  - "A line whose name isn't that of its step in the first 100 characters is refused with that step's number, and nothing of the rest is taken"
  - "ends is refused at a step that can't end the call, and holds at one without a name for its value"
  - "A call is refused at a step that calls nothing, and for a Function that the version doesn't have; a route is refused if one of its Functions isn't there, if this Function is in it, or if the name of one, or of this Function, stands as a word in the text of none before it, with the place of the first"
  - "runTool, publishPage, asking and then publishing of #710, written by hand, are taken; without publishPage they are refused"
  - "Read again with a Function whose steps have other numbers, the explanation says that it doesn't fit"
  - "A free call by a plain name is in this File only if exactly one Function outside others has the name there and nothing in this Function has it; the parameter gate, a method and an imported name are not"
tasks:
  - "The type and its limits"
  - "Checked against the steps"
  - "Calls and the route"
---

## Intent
What Claude writes about the steps of a Function can only stand at the step it was written for, and what it says of calls names code that is there.

## Interface
`FunctionExplanation::new(parts, &Inside, …) -> Result<_, ExplanationError>`, and `called_in(&InnerStep, &[Function]) -> Option<&Function>` for a call within the File.

## Notes
- The Glossary gets `Function explanation`: what the Narrator says of the steps of one Function, always labelled as generated.
- The texts of the Functions of a route are handed in by the caller. The Core reads nothing.

## Out of scope
Storing it (STO-0006), the socket (SVC-0016).
