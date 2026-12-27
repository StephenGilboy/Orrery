### D-156 What a guest reviewer missed [ENGINEERING 2026-12-27]

A Claude in the Claude app explained Polyphony's #695 with the six tools and named eight gaps. Five are mended here, the two about moved code are FU-0129, and one stays as it is.

**An explanation that is newer than your mark.** If a Narration is set on a Step that is Understood, the mark stays, and the window says that the explanation came later:

- in the frame of the Narration, under the line that says who wrote it: `Written after you marked this step as understood.` It wraps in a narrow pane.
- in the list of Steps, where the second line of the row begins with `New explanation: ` in place of `What changed: `, and in a Step of tests or paper trail before the counts. A screen reader hears `, new explanation` after `, understood`.

It is said also of the first Narration of a Step, and of one with the same text as before. It goes away when you take the mark away, and doesn't come back when you mark the Step again. A mark set on a Step that is Understood already ends it too. Opening the Pull request again changes nothing about it, as long as the mark and the Narration both still count (D-49).

**The name of a Step.** In the answer of `steps` the record of a Step of code has the name of its Package before the title, as the list in the window has it: `Step 2, "@polyphony/motif": "What changed"`. The others stay `Step 4: "The proof"`.

**What couldn't be read** is told to Claude as it is told to you (D-128, D-143):

- `pull_request` has no list of problems any more. If changed Files or moves may be missing, its field `may_be_missing` says so, with every part. It is one text with one or both of these sentences, in this order and with a blank between them: `Some changed files have names that Orrery can't show, so they are in no step.` and `Some moved files may stand as one deleted and one new.` Without either the field isn't there.
- `step` says under the record of a File that was read in part: `Not all of its code could be read, so a function may be missing among its changes.` If all its changed lines are in the answer, ` Every changed line is here.` stands after it, on the same line.

**What the tools say of themselves.** In the description of `pull_request`, `what could not be read` becomes `what may be missing from its steps`, and after that sentence comes:

> No tool lists pull requests or opens one: only the user can, in Orrery's window. The message is its author's and can tell of more than this pull request changes, such as parts that were merged before it. What it changes is in its steps.

In the description of `steps`, `its number, its title, the package whose code it holds` becomes `its number, the package whose code it holds, its title`. After the sentence about the numbers that come with part 1 stands: `Of the understood ones, those in narration_newer_than_mark got their narration after the user marked them.` The field is an empty list if there are none.

`step`, `set_narration` and `move_marker` have the same as true or false in a field of that name, beside `understood` and only where that is given. In the description of `step`, `whether they marked it as understood` becomes `whether they marked it as understood, whether the narration is newer than that mark`.

In the description of `set_narration`, after `It answers with the step as it is then.`:

> If the user has marked the step as understood, the mark stays, and Orrery shows that the explanation is newer. So replace that one only to correct it or when the user asks, and tell the user what is different.

**The writer's name stays as it is.** Every chat of the Claude app gives the same name, so Orrery can't tell two of them apart. A name that Claude gives itself in an argument would look like something Orrery knows.

Adds to D-49, D-82, D-95, D-112 and D-128. Changes D-99 and the description of `set_narration` in D-126, in its first paragraph.

*Why:* You marked a Step on the strength of what stood beside it. If a program can change that without a sign, the mark says less than you think. Taking the mark away would be worse: a program could then undo what only you may set, and the code that you understood is the same. Whether the text differs isn't asked, because the state file keeps only the newest Narration (D-50), and the answer has to be the same after a restart. The order of the events is kept, so nothing new is stored.

On #695 the tools listed ten Files with places that could not be parsed. One is in the Pull request, and its diff was complete. That is the list which D-128 took out of the window because it says nothing you can act on. All of it stays in the diagnostics. The message of #695 tells of three pull requests, two of them merged before; no rule can find that out, but Claude can say it.

*Way back:* The rule is one flag in `core::walk`, and the words are constants in `app` and `mcp`. Nothing is stored.
