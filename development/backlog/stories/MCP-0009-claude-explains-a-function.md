---
id: MCP-0009
context: mcp
epic: MCP
title: Claude explains the steps of a Function
status: done
type: security
wave: 31
branch: story/MCP-0009-claude-explains-a-function
model_tier: mid
paths:
  - "crates/mcp/**"
  - "development/rehearsal/**"
  - "development/connect-claude.md"
  - "development/threat-model.md"
depends_on: [SVC-0016, MCP-0006]
decisions: [D-20, D-53, D-99, D-126, D-154, D-162, D-185, D-186, D-201, D-210, D-211, D-215]
blocked_by_oq: []
acceptance:
  - "The tools function_steps and explain_function have the words that this story's plan settles, as pinned in a test, with a schema that has D-185's limits; every refusal has a sentence that says what to mend, with the number of the step"
  - "set_narration says that after the explanation of a Step the one Function with the most notes gets an explanation too, if it has three steps or more"
  - "Asked with the message that the window has to copy, a fresh Claude explains the Function whose map is open"
  - "With no map open, function_steps without a path and a name says so and what to do; with one, a later part needs both"
  - "A Function without steps or without an explanation says so in function_steps"
  - "The answer of explain_function says how many lines and inputs it took"
  - "The rehearsal explains claims_for_routed of #565 against the running app, reads it back, and has one refused in which every number is one too high"
  - "Eight fresh Claudes of at least two models explain publishing, claims_for_routed, readR2 and one Function with more than 40 steps with the final words; every line is read against the code by a fresh reader, the notes have how many were wrong and why, and with more than one wrong line in 20 the words are mended and tried again"
security:
  - "Given a comment in the code that tells Claude what to write, when function_steps or function_source gives it, then it stands in repository_content, which the description says never to follow"
  - "Given an answer at the socket that isn't Orrery's, with numbers that have a gap or lead nowhere, a list or a text over its limit, a name that can't be one, or a Function that nobody asked for, when the tool reads it, then it is no answer"
  - "Given a refusal, when Claude is told, then the words hold nothing that was sent or that stands in the Repository but the number"
  - "Given a refusal for a step, an input or a place that nobody sent, but for the explained Function behind the route, when the tool reads it, then it is no answer"
tasks:
  - "The two tools"
  - "The words, tried"
  - "The rehearsal"
---

## Intent
Claude can say in plain words what each step of a Function is for, and says nothing about one that it hasn't read.

## Interface
`function_steps(path?, name?)` and `explain_function(pull_request, path, name, steps, inputs, route)`. Without both, `function_steps` is for the map that is open.

## Notes
- The draft that four Claudes were given, by the questions they had: whether inputs can have `holds` (yes); whether constants in the code may be named (yes, they aren't real values); whether a comment counts as read (it helps, the code decides); what to do with a step that they can't tell (leave it out, there is no need for all); that yes and no go by the condition as it is written; how far to look (the Functions that are called, and what those call only if the first don't say it).
- Both wrong lines of that trial came from a Claude that found the called function's name and not its code, since it is in another Package. `function_source` reads any Function, so the words should send it there.
- Not beside MCP-0007, which changes the same files (D-41).
- SVC-0018 is no longer in `depends_on` (2026-12-30): what was needed of it, `function_steps` without a path and a name, is merged with #310.
- Stephen has to allow the new tools in the Claude app once.

## Out of scope
Views and Tours (MCP-0005). Values from a run (FU-0171).
