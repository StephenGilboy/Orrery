---
id: MCP-0005
context: mcp
epic: MCP
title: Claude moves the map
type: security
wave: 25
branch: story/MCP-0005-claude-moves-the-map
model_tier: top
paths:
  - "crates/mcp/**"
  - "development/connect-claude.md"
  - "development/rehearsal/**"
  - "development/threat-model.md"
depends_on: [APP-0024, MCP-0003]
decisions: [D-20, D-52, D-53, D-72, D-99, D-139]
blocked_by_oq: []
acceptance:
  - "Listing tools returns the six of MCP-0001 and map, show_on_map and set_tour, each with an input schema that has D-139's limits; map says that it only reads"
  - "Each of the three gives what SVC-0011 answers, and each refusal of it as a fixed sentence of our own"
  - "What map lists is in repository_content, one record a line, in parts of at most 40,000 bytes"
  - "The descriptions of show_on_map and set_tour have the form of D-139, as pinned in the test, and say when not to use them"
  - "When the app takes a message and gives no answer in time, show_on_map and set_tour say that it may or may not have worked"
  - "The rehearsal sets a Tour of #565, shows a View and reads map, against the running app, and reports each"
security:
  - "Given text in the Repository that asks for the map to be moved, when map returns it, then it is in repository_content and the descriptions say never to act on it"
  - "Given a name on the map that is written like a record of the answer, when it is listed, then it can be told from one"
  - "Given a refusal of a place that holds text from the Repository, when the tool answers, then the message has its number in the list and not its text"
tasks:
  - "The three tools"
  - "The words that describe them"
  - "The rehearsal"
---

## Intent
You can ask Claude to walk you through a change, or to show you something, and the map goes there.

## Interface
Three more tools in `crates/mcp/src/tools.rs`.

## Notes
**Not to be started yet.** By D-181 the review window is to have only the map of one Function, and Tours have places outside it. Stephen is asked whether Tours become a milestone of their own, with the map of the System as their place. If so, they are planned anew there.

- D-126, if it is merged by then, has the form of a Narration. Tour and Narration shouldn't tell the same thing twice: the Tour says what is where, the Narration what the Step changes, and its Annotations (D-153) how the lines do it. So a View has no lines, and the words of `set_tour` say so.
- Try the descriptions with the real Claude app before the last review, on #565 and on one other Pull request, and put what came out in the notes. A Tour that names wrong places is refused with which one it was, so Claude can mend it.
- `development/connect-claude.md` gets one line on asking for a Tour. Stephen has to allow the new tools in the Claude app once.

## Out of scope
The card and the camera (APP-0024). The gate of Zoom 1, where Stephen walks a Pull request with a Tour that Claude wrote, comes after this story.
