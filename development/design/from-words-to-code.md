# From the words to the code, and back to Claude

How a reader gets from an explanation to its lines (D-153, D-154), and from lines to Claude with a question (D-155). This page has what was compared and in which order it is built. Written on Dec 27, 2026, after the walk of #259.

**Try it:** https://claude.ai/artifact/VgXrzAAPRBiDH7jf3ad7TC has step 1 of #259 with its real lines, sample notes, and questions that nobody answers. It is a throwaway, and its diff is wider than the one beside the map.

## What the two walks showed

After #565 the explanation couldn't be followed at all, and got a new form (D-126). After #259 it could, and the way from there to the code was still the hard part. Two things then came out of going through one new function together, a few lines at a time:

- Stephen: trying to connect the explanation to the code took a lot of effort, where `line 148: what is going on here` “was much easier to understand”.
- Plain words beside three or four lines were understood, and so was a question about them.
- A line that asks a question and acts on the answer, in one, is easy to misread: it looks as if it always acted.

## What was compared

| | A. A sentence of the explanation is linked to its lines | B. The Tour goes through a function | C. Annotations: lines with words of their own |
| --- | --- | --- | --- |
| What you do | Press a sentence and see its lines, or a line and see its sentence | Press `Next` on the map | Read the note above the lines, and press `Next` |
| Order | That of the explanation: what was before, what is now, why | From the System down to the steps | That in which the code runs |
| Words beside the code | None that are about the code. The sentence says what is different for a person | One or two sentences for each step of the flowchart | One to three sentences for each few lines |
| A line that asks and acts | Lit up as a whole | A diamond with two ways, the best picture of it | Two Annotations, one for the question and one for the answers |
| Generated text that can be pressed | Yes, against D-126 | No | No |
| Needs | A way to mark a stretch of text and to check it | The whole of Zoom 1, up to APP-0024 and MCP-0005 | Nothing of the new map |
| Lines outside the flowchart, such as a query, a type or a test table | Yes | No | Yes |

**C is taken.** A answers “where is this in the code?”, and what was missing was “what does this code do?”. A sentence such as “after that the token is refused” has its lines in two files. B is the better picture for a branch, and comes later on top of C, with the same Annotations.

## With the Tour, not beside it

| | View and Tour (D-139, CORE-0015) | Annotation (D-153) |
| --- | --- | --- |
| About | The Pull request | One Step |
| Says | What is where, and what depends on it | How these lines do it |
| Points at | A place on the map, down to a step | Lines, down to a part of one |
| Lives in | The Tour, by itself | The Narration of the Step |

A View has no lines, and an Annotation has no place on the map: Orrery works that out from the lines, since each step knows its own. So whoever writes a Tour doesn't write the Annotations again, and there is one `Next` for each of two questions. If use shows that one is enough, a Tour can take the Annotations in at that point.

`Lines` in the Core, a side, a path and two numbers, is also what a note beside the code (D-135) will point with.

## A question from the diff

What Orrery needs is somebody at the other end. Claude is reached only through tools, and only while it works. Looked up on Dec 27, 2026:

| Way | What you do | Why or why not |
| --- | --- | --- |
| **Claude stays and waits in a tool** (taken) | Say one sentence at the beginning, then stay in Orrery | Works with what the clients do today. [Claude Code](https://code.claude.com/docs/en/mcp) lets a tool of a local server wait 30 minutes, and after two of them moves the wait into the background, so the chat stays free. The Claude app was seen to wait 90 seconds (D-99), so there Claude has to ask again each minute |
| Orrery pushes into an open session, by a [channel](https://code.claude.com/docs/en/channels-reference) | Start Claude Code with a flag, `--dangerously-load-development-channels`, each time | A research preview for the terminal only, whose rules may change. It needs no wait at all. The better way once it needs no such flag |
| [Events of the protocol](https://code.claude.com/docs/en/mcp) | Start Claude Code with a variable set, and ask it to subscribe | A beta, for the terminal only, and it needs a revision of the protocol that forbids channels |
| Orrery starts Claude Code itself for each question | Nothing but ask | It uses the plan and needs no key, but Orrery would start programs, which the gate refuses, and hand a model text from the repository with nobody watching. Each answer begins without knowing the talk so far. A decision for Stephen if the first way isn't enough |
| A [link](https://support.claude.com/en/articles/14729294-open-claude-desktop-with-a-link) that opens a new chat with a sentence typed | Press the button, then Return in Claude | It saves the typing and not the switch, and the new chat knows nothing of the old one. Later, beside `Copy` |

So the most that can be had now is one switch at the beginning. **With no Claude open at all** a question waits: Orrery says that nobody is listening, and you open Claude and say the sentence.

## Order

| | Story | What is there after it |
| --- | --- | --- |
| Notes | [CORE-0016](../backlog/stories/CORE-0016-annotations.md) | The type and its limits |
| | [STO-0004](../backlog/stories/STO-0004-annotations-in-the-state-file.md) | They are kept |
| | [SVC-0012](../backlog/stories/SVC-0012-annotations-over-the-socket.md) | They are checked against the Step |
| | [MCP-0006](../backlog/stories/MCP-0006-claude-writes-annotations.md) | Claude can write them |
| | [APP-0027](../backlog/stories/APP-0027-go-through-the-code.md) | **You can use them on a real Pull request** |
| Questions | [CORE-0017](../backlog/stories/CORE-0017-questions-about-lines.md) | A question, its answer and their limits |
| | [STO-0005](../backlog/stories/STO-0005-questions-in-the-state-file.md) | They are kept |
| | [SVC-0013](../backlog/stories/SVC-0013-questions-over-the-socket.md) | The window asks, a tool reads and answers |
| | [MCP-0007](../backlog/stories/MCP-0007-claude-listens-and-answers.md) | Claude listens |
| | [APP-0029](../backlog/stories/APP-0029-ask-about-the-lines.md) | **You can ask from the diff** |
| Later | [APP-0028](../backlog/stories/APP-0028-annotations-on-the-new-map.md) | The new map goes along with the notes |

**Notes come before questions.** Both name lines the same way, and an answer is drawn as a note is. In each set the tool and the window can be built at the same time.

**Neither needs the new map.** The diff pane stays as it is with that map, and only APP-0028 waits for the map. What they cost is a builder's place, of which there are two:

Stephen chose on Dec 27, 2026: **the questions come after all of Zoom 1.** The notes go on as planned. What he chose from:

| When the questions are built | What it means |
| --- | --- |
| Now, after the notes | One builder is on notes and questions, ten stories, while the other brings the new map into the window. What lies inside a function (IDX-0005 and what follows) waits for all ten |
| Right after the new map is in the window | The notes go beside APP-0020 and APP-0021. Then the questions, while the other builder goes on with the inside of a function |
| **After Zoom 1** | As D-135 had it. The questions come last, after the Tour |

APP-0021 and the two window stories here change the same shell files, so whichever is second takes the other in. That is a merge, not a reason for an order.

**The first thing to try** is the trial above, which needs no code. The first in the window is APP-0027. Without the check Claude can point at a wrong line in silence, and without the store a restart takes the notes away and leaves the words, so neither can be left out of it.

## Notes at lines that the diff leaves out

The diff shows changed lines with three around them. A note may be at any line of a File that has changes, and the diff then shows its lines too. That is in the first version, because the line that decides is often one that didn't change. It costs:

| Where | What |
| --- | --- |
| CORE-0016 | The function that picks the lines by change takes the lines that are wanted besides, and says under which change each note stands. It is the hardest part of the five stories. A run can then have no changed line, so what the window does with runs changes too |
| SVC-0012 | The query for the window's diff takes them from the Narration. The check gets simpler: does the File have these lines? |
| MCP-0006 | `function_source` numbers its lines, so that Claude needn't count |
| APP-0027 | The window asks for the diff again when a Narration comes. It does that already when `Whole file` is pressed, but only if what it asks for differs, so the Annotations have to be part of that |

Nothing more is stored, and it needs no story of its own. Without it each note would have to be near a change, and a wrong place could be refused more often. That was the first plan.

## How the words were tried

One agent that had read D-154 wrote eight Annotations for step 1 of #259 before it saw any others. All were right by D-153's rules at the first try. Its choice was close to the set written by hand for the trial. It found the rule of two Annotations for each line that asks and acts impossible to keep within eight, so the rule now has a limit. A second agent wrote five for step 1 of #565, which is Rust, and all were right too. It could not show the line that decides, which the Step leaves out, so now any line of the Step's files can have a note. Both had read the plan and used the answers of `step`, not Orrery's tools.

### With Orrery's tools

On December 28, 2026, six fresh Claudes got the real tools with D-154's words and the message that the window copies, and nothing about this plan. A large and a middle model each explained #259 (TypeScript, 6 Files), #565 (Rust, 10 Files) and #695 (35 Files).

| | Large | Middle |
| --- | --- | --- |
| #259, notes in each Step | 7, 5, 0 | 8, 5, 2 |
| #565 | 5, 5, 0 | 6, 6, 1 |
| #695 | 1, 7, 6, 7, 0 | 2, 7, 6, 8, 5 |

- **None of the 28 calls of `set_narration` was refused,** and each of the notes stands at the lines that its words are about. In five of the six runs a few lines were chosen that the diff leaves out, line 469 of #565 among them.
- **Nearly every question that decides what is different has a note,** and most lines that ask and act on it got one that says both, such as "The sign-in ends only if the request names the app it belongs to". Two notes for one line came once, where it helped. The counts are below.
- **The order of the code** was kept but for one note, which came after a line that runs later.
- **Documents** got no notes from the large model and one to five from the middle one. They do no harm, but nobody needs them.
- **A Step can only have notes in its own Files.** In Step 3 of #695 the line that decides stands in a File of Step 2. Both put their note there and wrote that Step 3 relies on it.

Counted in the Steps of code, at the questions that decide what is different:

| | Questions without a note | Lines that ask and act, with one note | With two |
| --- | --- | --- | --- |
| #259, large | Line 117 of `token.ts`, whether new tokens were given; the note at 118 says it | 7 | 0 |
| #259, middle | None | 8 | 0 |
| #565, both | None | 0, since 469 asks and 470 acts | 0 |
| #695, large | Line 28 of `input.ts`, whether one of the three texts is wrong, which the note at 207 of `motif.ts` says; and 173 there, which only hands on what the setup said | 9 | 0 |
| #695, middle | The same two | 8 | 1, line 206 of `motif.ts` |

The lines that ask and act are 118, 140, 142, 148, 149 and 187 of `token.ts`, 272 of `index.ts`, and for the middle model 158 of `token.ts`; in #695 they are 17 and 18 of `input.ts`, 138 of `call.ts`, 186, 206 and 207 of the shared `motif.ts`, and 42, 44 and 62 of Repertoire's.

So D-154's words stayed as they were. What is still missing is Stephen's judgement, once the window shows the notes (APP-0027).

## What isn't known

- Whether Claude chooses the lines that matter. The last note says how many changes have none; more than that Orrery can't tell.
- Whether the pane is wide enough. Beside the map a line has about 58 letters, and some lines of #259 take six rows.
- How long a chat keeps on listening before it stops by itself, and how much of the plan's use that takes. MCP-0007 measures both, in Claude Code and in the Claude app.
- Whether it is missed that a function which didn't change, in a File without a change, can't have a note or a question (FU-0126).
- Whether a question from Claude to the reader helps as much in the window as it did in the chat (FU-0127).
