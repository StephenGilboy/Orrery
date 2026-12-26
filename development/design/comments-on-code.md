# Comments on code: a proposal

Written on Dec 26, 2026, after the walk of #565. The same day Stephen chose A for the questions. D-135 has that and the defaults for the rest, and counts where this page differs.

## What it would be

You mark lines in the diff, or a function, and write a note beside them. A note is one of two kinds:

- **A question for Claude.** The answer appears beside the same lines, in the look of the explanations, marked as generated.
- **Something for the backlog.** It goes on a list of what this walk revealed.

Notes are kept in Orrery's own state file, with your marks. Nothing is written into the repository that is open, and Orrery still uses no network.

## What limits it

Claude reaches Orrery through its tools, and only while it works on something you sent it. Orrery can't start Claude. Looked up on the same day:

- The way in which a server could ask the app for an answer, called sampling in the protocol, is [deprecated since July 2026](https://modelcontextprotocol.io/docs/2026-07-28/learn/client-concepts), and we found nothing that says the Claude app has it.
- A link can open the Claude app with a [new chat and a message already typed](https://support.claude.com/en/articles/14729294-open-claude-desktop-with-a-link). You press send yourself. A link to a chat you already have opens it, without a message.

So one press in Claude is always yours, unless Orrery calls Claude itself, which needs a key and costs money for each answer.

## How a question could reach Claude

| | What you do | What it costs |
| --- | --- | --- |
| **A. They wait in Orrery** (recommended) | Write one or more questions while you read. Then say “answer my questions in Orrery” in the chat you use, or press `Ask Claude`, which opens a new chat with that sentence typed, and send it | Two new tools, one that reads the questions and one that answers. A new chat doesn't know what you said in the old one, but it can read the pull request |
| B. Only copied | Press `Copy`, go to Claude and paste | Least to build. The answer is in the chat, and beside the code only if you ask for that |
| C. Orrery calls Claude | Write the question, and the answer comes | An API key that Orrery has to guard, money for each answer, and code sent over the network by Orrery itself. Against the rule that we spend nothing (D-23) |

With A the link carries only that one sentence. The question and the place are read by the tool, so no text from the repository is in a link.

## Where a note for the backlog could go

| | What happens | What it costs |
| --- | --- | --- |
| **A. A list that Claude can read** (recommended) | The list stands in Orrery with the file, the lines and your words, and a button copies it. When you say so, Claude reads it and files each one where you want it, with what that chat may use, such as GitHub | One more tool. Orrery doesn't know whether a note was filed until you or Claude ticks it off |
| B. GitHub issues from Orrery | One press files it | Network and a GitHub credential in Orrery, which is open question 5 |

## What to watch for

- A question or an answer can hold text from the repository, so both are shown like an explanation: nothing in it can be pressed.
- The tool that reads the questions must give Claude your words marked as yours and the code marked as content. A comment in the code must not be able to pass for a question of yours.
- Lines move when a pull request gets another commit. A note is about one pair of commits and stays with it.

## What was Stephen's to choose

1. How a question reaches Claude: A, B or C.
2. Where a note for the backlog goes: A or B.
3. When: after the second walk and before the zoom, or after the zoom, when you could also comment on what the map shows. We would do it after the zoom's first level, because both change the same panes and you asked for the map first.
