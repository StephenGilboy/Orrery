---
id: SVC-0012
context: service
epic: SVC
title: Annotations over the socket, checked against the Step
status: done
type: security
wave: 22
branch: story/SVC-0012-annotations-over-the-socket
model_tier: top
paths:
  - "crates/core/src/walk/**"
  - "crates/core/src/change/lines/**"
  - "crates/core/tests/**"
  - "crates/service/**"
  - "crates/mcp/**"
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/answers.rs"
  - "crates/app/src/wire/**"
  - "crates/app/tests/**"
  - "development/threat-model.md"
  - "development/review/abuse-cases.md"
depends_on: [STO-0004, SVC-0004]
decisions: [D-20, D-53, D-82, D-94, D-96, D-130, D-153, D-154, D-157, D-159]
blocked_by_oq: []
acceptance:
  - "set_narration takes a list of Annotations, which can be empty, with side, path, first, last, part or null, and words; the list has to be there; step gives them back with the Narration; steps and what a command answers say how many there are"
  - "A Step without Annotations has an empty list in step and the count 0, and mcp's tools answer as today"
  - "An Annotation is taken if the Step has a File with changed lines that has its path on its side, by the old path on the base side if it was renamed, and that side of the File has all its lines, whether step gives them or not, as 468 to 470 of calls.rs in #565"
  - "A File of another Step, one without changed lines such as a binary or a moved one, and a line after the last are refused; so is a part that its line has not at all or more than once, compared with the text of the line as step gives it"
  - "Each kind of refusal in D-154 has a reason of its own, and the number of the Annotation where one is meant, also for words, lines and paths that the Core refuses; the Annotations are looked at one by one, each for everything, so the first that is wrong is named"
  - "The window's diff by change has the lines of the Annotations of the Step, and under which change each stands; what the Narrator reads with step has not, and is what it is today; when they become others it is read again with your place kept, and a press on Next change goes there also while others keep coming"
  - "If the diff can't be read again for other Annotations, the one that is there stays, and the next change of the state asks again"
  - "If one Annotation is refused nothing changes: the old Narration stays with its own Annotations, and nothing is stored"
  - "A line of 131,072 bytes before its newline is read and one of a byte more is refused as too long; a Narration of 4,000 characters with eight Annotations, each with 300 characters of words, a part of 200 and a path of 200, fits however it is escaped"
security:
  - "Given a path that is in the checkout but not in the Step, or one with .. in it, when an Annotation names it, then it is refused without a read for it"
  - "Given an Annotation refused for its part, when the answer and the log are read, then neither holds the part, the words, the path or the line"
  - "Given a list of Annotations of a wrong form with a text in it, when the answer and the log are read, then neither holds the text"
  - "Given an Annotation at the longest unchanged line of a File, when the Step just fits the limit of the service or that of the window, then every changed line that was in the window's diff without it is there with it"
  - "Given a program that sends the largest Narration without end on the Step with the most lines that a query may give, when the window is in use, then it still answers and the state file stays small"
  - "Given a Pull request that is no longer the open one, when Annotations arrive for it, then they are refused with the Narration"
tasks:
  - "The message and its answers"
  - "The check against the diff"
---

## Intent
Claude can say something about any line of a File that changed in this Step, and you see that line in the diff. Lines that aren't there are refused at once, to whoever can mend it.

## Interface
One more field in `Message::SetNarration` and in the answer to `step`, and the check in the service's commands, so that a Narration that comes another way is checked too.

## Notes
- At trust boundaries B4 and B5. Its review is two rounds and security-minded.
- `Refusal` needs a place for the number. The message takes the values as they come, a path as text and lines as numbers, and the service makes each Annotation of them. If the reader of the message did that, a wrong one would be no message at all, without a number.
- A test in `crates/mcp/tests` counts on 70,000 characters being too long for the socket, which they no longer are.
- The window's query has to be asked again when the Annotations change; what tells it is the plan's to choose.
- The lines that are there only for an Annotation don't count towards the limit of D-94 or the window's, and may take 1,000,000 bytes themselves (D-159).
- To check costs the reading of each File that is named, once. The command's lock isn't held meanwhile, and the Pull request is looked at again before it is stored.
- `FileDiff` and `StepDiff` are built field by field in the tests of `app`, so a new field changes them. Drawing stays APP-0027's.
- `mcp` names all fields of a message, so it has to hand in an empty list to compile. Its argument is MCP-0006's.

## Out of scope
The tool's argument and its words (MCP-0006). Drawing (APP-0027).
