---
id: SVC-0016
context: service
epic: SVC
title: The steps of a Function and their explanation, over the socket and for the window
type: security
wave: 29
branch: story/SVC-0016-steps-and-explanations-over-the-socket
model_tier: top
paths:
  - "crates/service/**"
  - "crates/mcp/src/**"
  - "crates/app/src/wire/**"
  - "crates/app/src/shell/**"
  - "crates/app/tests/**"
  - "development/threat-model.md"
  - "development/review/abuse-cases.md"
depends_on: [STO-0006, SVC-0012, SVC-0015]
decisions: [D-20, D-53, D-82, D-95, D-96, D-99, D-153, D-159, D-164, D-165, D-184, D-185, D-186]
blocked_by_oq: []
acceptance:
  - "The message function_steps gives for a Function of the open Pull request, in the head or if it was removed in the base, its inputs, its steps with number, name, lines, what they use, their ways with what each leaves, where the called code is if Orrery knows (D-186), and the explanation that it has, in parts as step does; a Function that can't be opened has the reason"
  - "Names are cut at 200 characters and a step lists at most 100 things that it uses, each with how much is left out, so that a Function with 2,000 steps and 100,000 lines of use is read to its end in parts that each fit into one message; a step with more ways than fit is split between two ways, and the next part says its number again"
  - "Without a path and a name function_steps answers for the Function whose map is open in the window, with both; if none is open it says so; the window tells the service when a map opens and closes, and the place is held in memory only"
  - "The message explain_function takes an explanation of CORE-0022 and answers with how many lines it has; each refusal has its own answer with the number, and none has a text from the Repository or from the message"
  - "The window's answer for an open Function has its explanation, the Function that each step calls where one is known, and by whom, and the route; a new explanation reaches the window without a second opening"
  - "An explanation that doesn't fit its Function any more is given to the window as that, and not its lines"
  - "One with 40 steps, 20 inputs and every text at its limit fits into one message, in characters of four bytes and in control characters written as escapes; one that is longer, by its paths or by emoji written as two escapes each, is refused as too long"
  - "Nothing of a Pull request that isn't open is given or taken"
security:
  - "Given a name of a step with a line break or written like a record, when function_steps answers, then it stands in quotes inside repository_content and can be told from a record"
  - "Given a program that sends explanations as fast as it can, when you use the window, then every press of yours works, and at most 200 Functions have one"
  - "Given a path in a call or a route that leads out of the Repository or to a File that was never read, when it is sent, then it is refused and no file is opened for it"
  - "Given a crafted Function that takes 10 seconds to open, when it is asked for over the socket again and again, then one is read at a time and the window's own question isn't behind more than one of them"
tasks:
  - "Giving the steps"
  - "Taking an explanation"
  - "For the window"
---

## Intent
Claude sees the same steps that you see, and what it says about them reaches the window at the right step or not at all.

## Interface
Two messages beside those of SVC-0012, and more in the answer of `service.inside`.

## Notes
At trust boundaries B4 and B5, so its review has two rounds and is security-minded. In `app` it hands on which map is open and takes the longer answer; drawing it is APP-0036's. Not beside SVC-0013 or SVC-0015, which change the same files (D-41). `mcp` lists all messages in one `match` and has to know the new ones to compile. A list of steps was to come with SVC-0011 for Views; that story can use this one.

## Out of scope
The tools and their words (MCP-0009). Drawing (APP-0036).
