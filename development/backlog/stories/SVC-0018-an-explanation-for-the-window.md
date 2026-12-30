---
id: SVC-0018
context: service
epic: SVC
title: An explanation and the open map, for the window
status: done
type: security
wave: 30
branch: story/SVC-0018-an-explanation-for-the-window
model_tier: top
paths:
  - "crates/core/src/walk/**"
  - "crates/core/tests/**"
  - "crates/service/**"
  - "crates/mcp/src/**"
  - "crates/mcp/tests/**"
  - "crates/app/src/wire/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/zoom/**"
  - "crates/app/tests/**"
  - "development/threat-model.md"
  - "development/review/abuse-cases.md"
depends_on: [SVC-0016]
decisions: [D-53, D-92, D-96, D-164, D-165, D-176, D-183, D-184, D-185, D-186, D-198, D-201, D-206, D-210, D-211, D-213]
blocked_by_oq: []
acceptance:
  - "Without a path and a name function_steps answers for the Function whose map is open in the window, with both; if none is open it says so; a message that leaves function out is refused; the window tells the service when a map opens and closes, and the place is held in memory only"
  - "A map that a list, the diagnostics or About this pull request stands in front of is still open, since closing them leads back to it"
  - "The window's answer for an open Function has its explanation, the Function that each step calls where one is known and it isn't in the Function itself, and by whom, and the route; a new explanation reaches the window without a second opening, also for a Function that you go back to, and while a value is followed"
  - "Orrery's own answer for a call goes before Claude's; Claude's is for the explained version only; a Function in the same File of the base has the path that the File has there"
  - "A moved Function is explained as the head has it, and what its old steps call is in the File that it came from"
  - "An explanation that doesn't fit its Function any more, or whose Function can't be opened in the version that it is about, is given to the window as that, and not its lines; that is so too if neither Commit can be taken apart"
  - "A Function without an explanation has none, and an open Pull request without one is as today"
security:
  - "Given a program that sends explanations as fast as it can, when you use the window with a map open, then every press of yours works, and no frame waits for a disk"
  - "Given a map that is opened and closed at once while a command waits for the disk, when function_steps asks for the open map, then none is open, and the window waited for nothing"
  - "Given a program that is connected, when it sends anything, then which map is open doesn't change"
  - "Given a crafted Function that takes 10 seconds to open and is asked for over the socket again and again, when you open another map in the window, then its steps are there without waiting for the socket's readings"
  - "Given a map that is open, when another Pull request is opened, then nothing of the first is given for the open map"
tasks:
  - "Which map is open"
  - "What is said of a Function, in the answer for the window"
  - "A newer explanation reaches the open map"
---

## Intent
What Claude says about the steps of a Function is in the window at once, at the right step or not at all, and Claude can be asked about the map that you look at without its name.

## Interface
More in the answer of `service.inside`, and `null` for the Function in `function_steps`.

## Notes
Split off SVC-0016 in its plan review, together with its acceptance lines 3 and 5 and half of 6. At trust boundaries B4 and B5, so its review has two rounds and is security-minded. Nothing is drawn here: that is APP-0036's. Two things are for its plan to settle: what the window's thread may wait for when it tells which map is open (D-92), and that the rules on which call is whose are in the Core.

## Out of scope
The tools and their words (MCP-0009). Drawing (APP-0036).
