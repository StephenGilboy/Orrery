---
id: MCP-0001
context: mcp
epic: MCP
title: The local server for the Claude app
type: security
wave: 8
branch: story/MCP-0001-local-server
model_tier: top
paths:
  - "crates/mcp/**"
  - development/connect-claude.md
depends_on: [SVC-0004, MCP-0002]
decisions: [D-07, D-20, D-43, D-52, D-53, D-56]
blocked_by_oq: []
acceptance:
  - "Listing tools through an in-memory MCP client returns exactly six, each with an input schema: pull_request, steps, step, function_source, set_narration and move_marker"
  - "step with 1 returns the diff lines and Function changes of Step 1, as the socket gave them, with the Pull request's id"
  - "After set_narration, the state shows the text with the generated flag and the name of the client that wrote it, as the client gave it"
  - "When the app takes a message and gives no answer in time, set_narration and move_marker say that it may or may not have worked and to read the Step before trying again, and a tool that only reads says to try again"
  - "With the app not running, every tool returns the app is not running and the server stays up, and works again once the app is there; with no Pull request open, every tool returns no pull request is open"
security:
  - "Given a name or path that is not a Function of the open Pull request's two Snapshots, when function_source is called, then it is refused"
  - "Given text in the Repository that reads like an instruction, when a tool returns it, then it sits in a field named as Repository content and never in a tool description or an error message"
  - "Given set_narration or move_marker with the id of a Pull request that is not the open one, or with none, when it is called, then it is refused and nothing changes"
tasks:
  - "Research"
  - "A client for the socket, with a time limit"
  - "The six tools"
  - "The two states with nothing to read"
  - "The steps for HUMAN-03"
---

## Intent
Claude can read the Pull request you have open and write an explanation beside it. It gets the six things and no way to anything else.

## Interface
Stdio to the Claude app, and a client of SVC-0004's messages to the running app. It connects once for each call and closes, so an idle server never holds one of the four places. Log lines go to standard error. The tools write nothing on standard output that is not MCP.

## Notes
- Its review is two rounds and security-minded. `## Research` in the plan is required, the MCP security guidance included.
- The tests use a socket served by the test. The first real call is MCP-0003, before Stephen's HUMAN-03. What MCP-0002 found about the Claude app comes first in the survey.
- Sending the same Narration again is safe: CORE-0004 proves that twice leaves the same state as once.
- `development/connect-claude.md` holds HUMAN-03's exact steps, with a check of what must be in place first, and the message of D-56 word for word.
- A very large Step may be more than Claude can take in one answer (FU-0005). To try the parts on something real and bigger than #565, use Polyphony's #538 (58111b8b): its tests and its paper trail are one Step each, of about 80,000 bytes of `git diff`. #64 is bigger still, with about 219,000 for its tests. Code is split by Package, so its Steps are smaller.
- At trust boundary B4.

## Out of scope
The run against the real app (MCP-0003). How well Claude explains: the first Narration you read is at HUMAN-04.
