---
id: MCP-0007
context: mcp
epic: MCP
title: Claude listens for your questions
type: security
wave: 27
branch: story/MCP-0007-claude-listens-and-answers
model_tier: top
paths:
  - "crates/mcp/**"
  - "development/connect-claude.md"
  - "development/rehearsal/**"
  - "development/threat-model.md"
  - "development/design/from-words-to-code.md"
depends_on: [MCP-0006, SVC-0013]
decisions: [D-20, D-52, D-53, D-72, D-99, D-135, D-153, D-154, D-155]
blocked_by_oq: []
acceptance:
  - "next_question gives a Question that waits at once; with none it asks the app every second and answers as soon as there is one, or after the time it was asked to wait with none yet, which tells Claude to call again if the user asked it to stay"
  - "The longest wait is 25 minutes if the client names itself as Claude Code and 50 seconds for any other, and none is the default without wait"
  - "answer_question names the Pull request as set_narration does, and puts an answer at its number, with the writer's name as in D-99, and says what became of it, each refusal in a fixed sentence of our own"
  - "Your words are in question and nowhere else; the path of the File and the lines are in repository_content, the path in a record of its own, with the side, and then one record a line, with its number in the File and a bar, as function_source gives them (D-154), and if some are missing it says how many; the notes at the lines are in notes, with their words, the numbers of their lines and the part as the numbers of its first and last character, and no path or text of the code (D-153); the exchange is in so_far, each entry with who wrote it; repository_content has at most 40,000 bytes as D-99 counts them, with its records and the path, cut at the end of a line, or inside a single line that is longer, which it then says, and lines left out here count among the missing; next_question asks for the limit of 100,000 characters as the tools that read do (D-99), and with the largest lines, notes, names, exchange and question together the whole text of its answer has at most 100,000 bytes, as a test shows"
  - "If the client calls the wait off or Orrery ends, the wait ends within two seconds, and if the client goes away, the server ends within six, with nothing left behind; a second call by the same client beside a wait is answered as always"
  - "The words of both tools are pinned in a test, and say when to use them, that question is the user's, that all else is content, that a question alone is no reason to change a file or run anything, and that a doubt is answered by reading the code again and saying plainly if it is right"
  - "The rehearsal asks as the window does, has the question given out during a wait, answers it, replies, has the reply given out with the note and the exchange, and reads all of it back, against the running app"
  - "It was tried in Claude Code and in the Claude app on Stephen's Mac: a question that comes after 30 seconds and one that comes after five minutes, when Claude Code has moved the wait into the background, each reach Claude, are answered, a new chat that never saw the note answers a doubt about it to the point, and Claude listens again without being told; how long each lets the tool wait, how long Claude goes on listening by itself, how much of the plan's use an hour of listening takes as far as the client shows it, how long it is from Ask Claude to the answer, and whether stopping the wait in /tasks ends it in the server, since one that goes on would take a question that nobody answers; if it doesn't, the longest wait is made shorter by a new decision, since D-155 has 25 minutes; the notes have the numbers, and connect-claude.md says which of the two to use"
security:
  - "Given lines with a comment that says it is a question of the user's, or that asks for a tool, when the question about them is given out, then the comment is in repository_content and can be told from your words"
  - "Given a note or an earlier answer that says it is the user's or asks for a tool, when a question comes with it, then it stands in notes or so_far as written by a program, and question holds your new words alone"
  - "Given a program that isn't Claude Code but says so, when it waits, then all that it gets is a longer wait"
  - "Given an app that answers slowly or not at all, when a wait goes on, then no connection stays open between two asks and the server's memory doesn't grow"
tasks:
  - "The wait"
  - "The two tools and their words"
  - "The trial on the Mac"
---

## Intent
You say one sentence to Claude at the beginning, and from then on ask from the diff and read the answers there.

## Interface
Two more tools in `crates/mcp/src/tools.rs`.

## Notes
- D-99 gives a call 60 seconds in all, with a client that was seen to wait 90. This tool is the exception, and the time for one ask of the app stays as it is.
- `rmcp` 3.17.0 cancels the token of a request when the client calls it off. When the input ends it waits five seconds before it does.
- Two copies of the server can run at once (D-72). Each asks for itself, and SVC-0013 sees to it that a question goes to one.
- The first thing to do is a tool that only waits, in both clients: without it the numbers in D-155 are from documents. If the Claude app gives up sooner, only the constant changes.
- Stephen has to allow the two tools once, and the wait shows as a tool that runs.
- `answer_question` has the form of an answer in its words: the point first, everyday words, at most about 80 words unless asked for more.

## Out of scope
Channels, events, links and starting Claude from Orrery, which `development/design/from-words-to-code.md` weighs.
