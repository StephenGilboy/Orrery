---
id: SVC-0016
context: service
epic: SVC
title: The steps of a Function and their explanation, over the socket
status: done
type: security
wave: 29
branch: story/SVC-0016-steps-and-explanations-over-the-socket
model_tier: top
paths:
  - "crates/service/**"
  - "crates/core/src/walk/**"
  - "crates/core/src/world/sides.rs"
  - "crates/core/src/world/mod.rs"
  - "crates/core/tests/**"
  - "crates/store/src/state/**"
  - "crates/store/tests/**"
  - "crates/mcp/src/**"
  - "crates/mcp/tests/**"
  - "crates/app/tests/**"
  - "development/connect-claude.md"
  - "development/threat-model.md"
  - "development/review/abuse-cases.md"
depends_on: [STO-0006, SVC-0012, SVC-0015]
decisions: [D-20, D-53, D-82, D-92, D-95, D-96, D-99, D-153, D-159, D-164, D-165, D-184, D-185, D-186, D-198, D-201, D-204, D-210]
blocked_by_oq: []
acceptance:
  - "The message function_steps gives for a Function of the open Pull request, in the head or if it was removed in the base, its inputs, its steps with number, name, lines, what they use, their ways with what each leaves, where the called code is if Orrery knows (D-186), and the explanation that it has whole, or that it can't be read or doesn't fit any more, in parts as step does; a Function that can't be opened has the reason, and one that the head has and only the base could take apart is such a one"
  - "The name of a step or an input is sent as D-201 wants it back, at most 100 characters, and every other text is cut at 200; a step lists at most 100 things that it uses and 100 ways, and a Function 100 inputs, each with how much is left out, so that a Function with 2,000 steps and 100,000 lines of use is read to its end in parts that each fit into one message; a step with more ways than fit is split between two ways, and the next part says its number again"
  - "The message explain_function takes an explanation of CORE-0022 and answers with how many lines it has; each refusal has its own answer with the number, and none has a text from the Repository or from the message"
  - "An explanation that doesn't fit its Function any more is given by function_steps as that, and not its lines"
  - "One with 40 steps, 20 inputs and every text at its limit fits into one message, in characters of four bytes and in control characters written as escapes; one that is longer, by its paths or by emoji written as two escapes each, is refused as too long"
  - "Nothing of a Pull request that isn't open is given or taken"
  - "A Function without steps, inputs or an explanation says so in empty lists and none"
  - "What Claude said is there after a restart, and one that can't be stored is refused"
security:
  - "Given a name of a step with a line break or written like a record, when function_steps answers, then it stands in quotes inside repository_content and can be told from a record"
  - "Given a program that sends explanations as fast as it can, when you use the window, then every press of yours works, and at most 200 Functions have one"
  - "Given a path in a call or a route that leads out of the Repository or to a File that was never read, when it is sent, then it is refused and no file is opened for it"
  - "Given a crafted Function that takes 10 seconds to open, when it is asked for over the socket again and again, then one is read at a time and the window's own question isn't behind more than one of them; a reading that never ends keeps one connection, the others are told after 20 seconds, and another Pull request that is opened has its steps"
  - "Given a line with a text in any field, a field that isn't known at any level, or a name of no message, when it is refused, then neither the answer nor the log holds the text"
  - "Given a Function that the Pull request lacks, when an explanation of it is refused, then its path and name are in neither the answer nor the log"
tasks:
  - "Giving the steps"
  - "The parts, and a stored explanation read back"
  - "Taking an explanation"
---

## Intent
Claude sees the same steps that you see, and what it says about them is kept at the right step or not at all. That it reaches the window is SVC-0018's.

## Interface
Two messages beside those of SVC-0012.

## Notes
At trust boundaries B4 and B5, so its review has two rounds and is security-minded. What the window gets was split off as SVC-0018 in the plan review. Not beside SVC-0013 or SVC-0015, which change the same files (D-41). `mcp` lists all messages in one `match` and has to know the new ones to compile. A list of steps was to come with SVC-0011 for Views; that story can use this one.

## Out of scope
The tools and their words (MCP-0009). The window (SVC-0018). Drawing (APP-0036).
