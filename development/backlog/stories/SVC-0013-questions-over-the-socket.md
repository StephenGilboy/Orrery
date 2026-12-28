---
id: SVC-0013
context: service
epic: SVC
title: Questions over the socket
type: security
wave: 34
branch: story/SVC-0013-questions-over-the-socket
model_tier: top
paths:
  - "crates/service/**"
  - "crates/mcp/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/wire/**"
  - "crates/app/tests/**"
  - "development/threat-model.md"
  - "development/review/abuse-cases.md"
depends_on: [STO-0005, SVC-0012]
decisions: [D-20, D-50, D-53, D-92, D-94, D-96, D-99, D-135, D-153, D-155]
blocked_by_oq: []
acceptance:
  - "The window can ask a Question about 1 to 200 lines, one after the other, that a File of the current Step with changed lines has on one side, whether the Step's diff shows them or not, reply to one by its number, also if no Step has its File any more, and remove one; when asking, a File that isn't in the Step and lines that it doesn't have are refused"
  - "A message gives the oldest Question without an answer that isn't with somebody already: its number, the first Step that has its File, its Lines, their text, the Annotations it keeps, each with its words, its lines and its part as the numbers of its first and last character, as step gives them (D-153), for a reply the exchange so far, and the words; if there is none it says so at once"
  - "A Question that was given out isn't given again for 10 minutes unless it was answered, and after that it waits again; this is held in memory only, so after a restart all without an answer wait"
  - "A message puts an answer at a number, with the id of the Pull request; for a number that isn't there, for one that already has a reply, and for an answer that is empty or over 4,000 characters, it is refused, each with a reason of its own"
  - "The window learns whether a program has asked for Questions in the last 10 seconds, and which Questions are with one, without reading anything again"
  - "The window's diff by change has the lines of the Questions of the Step, by the rule of D-153, and under which change each stands"
  - "A Question's lines are given out up to 40,000 bytes, counted as in D-99, cut at the end of a line, or inside the first line if that alone is longer; then it says how many lines are missing, and whether the last one given is cut"
  - "The exchange so far is given in its order, each entry with who wrote it, up to 20,000 bytes counted as in D-99; over that the oldest are left out and it says how many, but the answer that is replied to is always given whole"
  - "A Question whose File is in none of the Steps any more is given with its number, its words and the text of its lines, and says that no Step has them"
security:
  - "Given any program on the socket, when it sends a message to write, change or remove a Question, then there is no such message and nothing changes"
  - "Given a program that asks for Questions a thousand times a second, when the window is in use, then the window still answers, no log grows by a line for each, and no Question is lost"
  - "Given a Pull request that is no longer the open one, when an answer arrives for it, then it is refused, also if the open one has a Question with the same number"
  - "Given a Question or an answer, when any log or refusal is read, then it holds neither"
  - "Given an answer with a link, marks or our own words, when it is kept, then it carries its writer and that it was generated, and can't be set as a Question, and in an exchange it is given as a program's, not as yours"
tasks:
  - "Asking and removing, for the window"
  - "Giving out and answering, for the Narrator"
  - "Who is listening"
---

## Intent
Your questions can be read and answered by the Narrator and written by nobody but you.

## Interface
Two messages in `service::socket`, and commands to ask, reply and remove and a query for the window.

## Notes
- At trust boundaries B4 and B5. Its review is two rounds and security-minded.
- **No message waits.** The server for Claude asks again every second or so. A message that waited would hold one of the four connections and need a way to be called off.
- Any program that runs as you can read your questions and answer them, as it can read the Pull request and write Narration today. The threat model says so.
- `Claude is listening` can be made to show by any such program. It says that somebody asks, no more.

## Out of scope
The tools (MCP-0007). The window (APP-0029).
