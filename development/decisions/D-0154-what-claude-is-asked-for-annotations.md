### D-154 What Claude is asked for with Annotations [ENGINEERING 2026-12-27]

`Where to look` leaves the form of D-126, since an Annotation shows what it could only name. In the description of `set_narration` the part from `**Where to look**` to the end becomes:

> In the code, the pass is called `claims`. (One such line at the end, with the code's own words for what you described.)
>
> Leave out a part that the step has nothing for. Use everyday words, short sentences and one word for one thing. When you first mention a part of the system, say in a few words what it does. Names from the code stand in `backticks`, only in the last line. Orrery shows **bold**, `code`, lists with - and code blocks between ``` lines; everything else, links too, is shown as typed.
>
> The user gets from the explanation to the code by `annotations`: a few lines of this step's files at a time, each with your words right above its lines, such as "Line 148: what happens here", and a button for the next. Orrery writes the line number. Write them for whoever has just read the explanation and now wants to see it happen.

The line on the most words becomes `At most 120 words without the annotations, unless the user asks for more, in this form:`.

The argument `annotations` says of itself:

> As few as show how it works, often three to six and eight at most, in the order in which the code runs, not that of the files. Begin where it is set off. Then follow it to the questions that decide what is different now, and what happens for each answer. Last comes what makes it work that stands elsewhere. Several early returns that all mean the same can be one annotation. The line that decides is often one that didn't change: read the function with function_source. Take removed lines only if what they did is the point. Leave out what is only renamed, moved, written to a log or explained in a comment; an example that runs as a test can be worth one. Give an empty list if there is nothing to go through, as in most documents.

And its fields:

| Field | Its words |
| --- | --- |
| `side` | `head for lines as they are after the pull request, base for removed ones.` |
| `path` | `The path of the file on that side, as step gives it. For a file that was renamed the base has the old one.` |
| `first`, `last` | `The number of the first line and of the last, on that side, as step or function_source gives them. One to eight lines as a rule, 20 at most. They can be any lines of a file that step gives with changed lines, also ones that the diff leaves out: Orrery shows them.` |
| `part` | `Only for an annotation of one line: the exact text of the part that is meant, which stands in the line once. If a line both asks something and acts on it, and it matters that it acts only sometimes, give two annotations: first the question, then what happens if the answer is yes and if it is no.` |
| `words` | `One to three short sentences in everyday words, 300 characters at most, as plain text. Say what happens here and for whom, not how the code is written. If a value has a meaning that can't be seen, such as null for go on as before, say it.` |

All but `part` are required, and so is `annotations`, so that leaving them out is a choice. Each refusal is a fixed sentence, with the number of the first Annotation that is wrong, counted from 1, and `Nothing was changed.` after it:

| What is wrong | What the tool says |
| --- | --- |
| More than eight | `There are more than 8 annotations. Keep those that decide what happens.` |
| No words, or over 300 characters | `The words of annotation 3 are empty or have more than 300 characters.` |
| `last` before `first`, a 0, or over 20 lines | `Annotation 3 has no lines, or more than 20. Give first and last in order.` |
| A path that can't be one, a File that isn't in the Step or has no changed lines, or lines that it doesn't have on that side | `Annotation 3 names lines that no file of this step has on that side. Read the step again.` |
| A part in an Annotation of several lines, an empty one, or one over 200 characters | `The part in annotation 3 needs an annotation of one line, and 1 to 200 characters. Leave it out if the whole line is meant.` |
| A part that isn't in the line once | `The part in annotation 3 isn't in its line exactly once. Copy it from the step.` |

What isn't even of the right kind, such as a word in place of a number, is refused as arguments that don't fit the schema, as today. The text is looked at before the Annotations, and the Annotations one by one, each for all of this in the order of the table.

**`function_source` numbers its lines.** Each line of `repository_content` begins with its number in the File and a bar, as `step` has them, and its description says so. Until now it gave the text as it is with the number of the first line beside it, and whoever wanted line 469 had to count. That would put notes at a wrong line that nobody can refuse, since it is there. A line that is cut between two parts goes on without a number, as `starts_inside_a_line` says.

What you say to Claude in the chat stays as in D-126.

Takes the place of the words of `set_narration` in D-126, which otherwise stays, and changes what D-99 says of `function_source`.

*Why:* The questions are asked for by name because a line that asks and acts at once is the easiest to misread. Not every such line gets two: step 1 of #259 has ten of them. The order of running is asked for because the diff has another. They stay few because each one is a press, and a Function told line by line is no easier than its code. `Where to look` and Annotations would say the same twice.

*How it was tried:* What came out is in `development/design/from-words-to-code.md`. No Claude has written them with the real tool: MCP-0006 tries that, and changes the words by a new decision if it has to.

*Way back:* The words are constants in `crates/mcp`.

**Changed by D-157** (2026-12-27): the form of a part, such as an empty one, is looked at before the File and its lines, so the order of the table isn't quite the order of the refusals.

**Amended by D-185** (2026-12-28): after the explanation of a Step, Claude explains the steps of one Function.
