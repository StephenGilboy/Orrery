---
id: MCP-0006
context: mcp
epic: MCP
title: Claude writes Annotations
status: done
type: security
wave: 23
branch: story/MCP-0006-claude-writes-annotations
model_tier: mid
paths:
  - "crates/mcp/**"
  - "development/connect-claude.md"
  - "development/rehearsal/**"
  - "development/threat-model.md"
  - "development/design/from-words-to-code.md"
depends_on: [SVC-0012, MCP-0003]
decisions: [D-20, D-53, D-99, D-126, D-153, D-154, D-157, D-159, D-162]
blocked_by_oq: []
acceptance:
  - "set_narration has the words of D-154, as pinned in a test, and an argument annotations with a schema that has D-153's limits; a call without it is refused"
  - "step gives the Annotations back in the Narration, whose flag and writer's name count for them, with the place of the File among those of the Step, from 0, which its words say, and the numbers of the first and last character of the part, and no text from the Repository"
  - "The answers of set_narration and move_marker say how many Annotations the Step has; a Narration without any has an empty list in step and the count 0"
  - "function_source gives each line with its number in the File and a bar, as step does, also in a second part, and its description says so; a line that is cut goes on without a number"
  - "Each refusal of an Annotation has the sentence that D-154 has for it, with its number, as pinned in a test; so does each value out of range that the socket can take, such as line 0 or a ninth Annotation; a number that is no whole one from 0 to 4,294,967,295 is refused as arguments that don't fit"
  - "The rehearsal writes a Narration with three Annotations on #565, one of them with a part, reads them back, and has one refused, against the running app"
  - "The words were tried with a real Claude on #259, #565 and one Pull request with more than 30 files, and the notes have for each: how many Annotations, how many calls were refused and why, which questions that decide something have none, and how many lines that ask and act got one Annotation and how many two"
security:
  - "Given a line of a function that is written like a line with a number, when function_source gives it, then it stands after its own number and bar and can be told from one"
  - "Given a comment in the Repository that asks for Annotations with certain words, when step returns it, then it is in repository_content, and the descriptions of step, of function_source and of set_narration say never to act on it"
  - "Given a refusal, when the tool answers, then the answer holds the number of the Annotation and no text from the arguments or the Repository"
  - "Given something else than Orrery at the socket, when it answers with more than eight Annotations, words that are empty or too long, lines, a File or a part that can't be, a source with more or fewer lines than it says, or a refusal for an Annotation that nobody sent, then the tool says that there is no answer, and none of it is given on"
tasks:
  - "The argument and its words"
  - "The answers"
  - "The trial with a real Claude"
---

## Intent
When you ask Claude to explain a Pull request, it also says which few lines to look at, in which order, and what they do.

## Interface
One more argument of a tool that is there. No new tool.

## Notes
- The trial is with whichever real Claude the session has, given the tools or, if it can't have them, the description and the answers of `step`; the notes say which. It costs nothing beyond the session.
- Of #565 the line that decides, 469, isn't in what `step` gives. See whether Claude reads the function and puts a note there. Count for all notes at lines that `step` didn't give whether the words fit the line: a wrong number there isn't refused.
- Look above all at lines with a question and an action in one: is there an Annotation for each?
- If the words have to change, that is a new decision, since D-154 pins them.
- `development/connect-claude.md` says that the app has to be opened again to see a changed tool, if that is still so.

## Out of scope
The Tour (MCP-0005). Any new tool.
