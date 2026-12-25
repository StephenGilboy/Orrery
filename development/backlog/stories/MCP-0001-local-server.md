---
id: MCP-0001
context: mcp
epic: MCP
title: The local server for the Claude app
status: done
type: security
wave: 8
branch: story/MCP-0001-local-server
model_tier: top
paths:
  - "crates/mcp/**"
  - crates/service/src/api/mod.rs
  - AGENTS.md
depends_on: [SVC-0004, MCP-0002]
decisions: [D-07, D-20, D-43, D-52, D-53, D-72, D-96, D-99, D-100]
blocked_by_oq: []
acceptance:
  - "Listing tools through an in-memory MCP client returns exactly six, each with an input schema: pull_request, steps, step, function_source, set_narration and move_marker"
  - "step with 1 returns the diff lines and Function changes of Step 1, as the socket gave them, with the Pull request's id"
  - "An answer of a tool that reads, with a content over 40,000 bytes, comes in parts that say how to ask for the next, and together they are the whole, also if a Narration is set in between"
  - "A File without lines says why, in words, for each of the eight reasons"
  - "After set_narration, the state shows the text with the generated flag and the name of the client that wrote it, as the client gave it, and for the Claude app with Claude in front"
  - "When the app takes a message and gives no answer in time, set_narration and move_marker say that it may or may not have worked and to read the Step before trying again, and a tool that only reads says to try again"
  - "With the app not running, every tool returns the app is not running and the server stays up, and works again once the app is there; with no Pull request open, every tool returns no pull request is open"
security:
  - "Given a name or path that is not a Function of the open Pull request's two Snapshots, when function_source is called, then it is refused"
  - "Given text in the Repository that reads like an instruction, when a tool returns it, then it sits in a field named as Repository content and never in a tool description or an error message"
  - "Given set_narration or move_marker with the id of a Pull request that is not the open one, or with none, when it is called, then it is refused and nothing changes"
  - "Given a refusal whose words hold a path, or an object of arguments that holds text from the Repository, when the tool answers, then its error message holds neither"
  - "Given a path, a name, a message or a line of a File that is written like a record of the answer, also right where a part is cut, when it is in an answer, then it can be told from one"
  - "Given a Narration that reads like an instruction, when step gives it, then it has its generated flag and its writer beside it, and stands nowhere else"
  - "Given a program at the socket that sends no newline, no end or no JSON, when a tool is called, then the call ends in time and the server stays up"
tasks:
  - "Research"
  - "A client for the socket, with a time limit"
  - "The six tools"
  - "The two states with nothing to read"
---

## Intent
Claude can read the Pull request you have open and write an explanation beside it. It gets the six things and no way to anything else.

## Interface
Stdio to the Claude app, and a client of SVC-0004's messages to the running app. It connects once for each call and closes, so an idle server never holds one of the four places. Log lines go to standard error. The tools write nothing on standard output that is not MCP.

## Notes
- Its review is two rounds and security-minded. `## Research` in the plan is required, the MCP security guidance included.
- The tests use the real socket with its fixture, and one of the test's own where the app misbehaves. The first real call is MCP-0003, before Stephen's HUMAN-03. What MCP-0002 found about the Claude app comes first in the survey.
- Sending the same Narration again is safe: CORE-0004 proves that twice leaves the same state as once.
- The steps for HUMAN-03 are MCP-0004's (D-100).
- A very large Step may be more than Claude can take in one answer (FU-0005). To try the parts on something real and bigger than #565, use Polyphony's #538 (58111b8b): its tests and its paper trail are one Step each, of about 80,000 bytes of `git diff`. #64 is bigger still, with about 219,000 for its tests. Code is split by Package, so its Steps are smaller.
- At trust boundary B4.

## Out of scope
The run against the real app (MCP-0003). How well Claude explains: the first Narration you read is at HUMAN-04.
