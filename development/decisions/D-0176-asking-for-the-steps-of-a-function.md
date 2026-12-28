### D-176 Asking for the steps of a Function [ENGINEERING 2026-12-28]

**When.** The window asks for a Function's steps once the map is on its way to it, or, without a move, once it is the innermost thing under the middle whose floor has begun to open. So the wheel asks as early as a click.

**One at a time.** One thread reads Functions, and of those that wait it takes only the newest, as it is with diffs (D-94).

**What is dropped.** An answer counts if the Pull request is still open and you went into no other Function since. The map keeps what it knows of the last two Functions, also that one can't be opened. A third is asked for anew, and the service mostly has it (D-165).

**On the empty floor** stands one of these, and a reader hears it when it changes:

| When | Words |
| --- | --- |
| Before it is asked for | `Nothing here yet` |
| Until the answer is there | `Reading the steps` |
| Neither Commit can be taken apart | the reason alone, that of the shown Commit |
| The shown Commit can't, the other can | `The steps in this version can't be shown.` and the reason |
| They couldn't be read | `The steps can't be read:` and why |
| Nothing goes in, happens or comes out | `No steps to show here` |

The reasons:

| Reason | Words |
| --- | --- |
| Not in its File | `Orrery can't find this function in its file` |
| No body | `This function is only declared, so it has no steps` |
| Doesn't parse | `Orrery can't make sense of this function's code` |
| Over 2,000 steps | `This function has more than 2,000 steps, which is too many to show` |
| Over 32 deep | `This function has steps more than 32 deep, which is too deep to show` |
| Too many lines of use | `The steps of this function use more than Orrery can follow` |

**`Try again`** stands below the map, in the place of `Go to step N`, while you are in front of a Function or on the way to one for which the Repository couldn't be read or the system gave no thread, whatever is selected. A press asks once more. Elsewhere the reason isn't on the floor, and a press would ask nothing. Everything else would end the same way again.

**A change that nothing drawn shows.** `something that isn't drawn here changed` follows the words of a Function that both Commits have, below the map and for a reader, if no sheet, step, way or line of it differs, but something else in its text or a left-out call does, or the World says that its code changed (D-140), such as one that only became `async`. The World can't say of a test whether code changed, so there any change counts. Of one with only another doc comment the words say that already. Nothing is said if only one Commit could be taken apart, since then nobody knows, and D-175 has a sentence for it.

Adds to D-149 and D-175, and changes the lines on the empty floor of D-175.

*Why:* An empty floor without a reason looks like a Function without steps, and one without a sign of its change looks unchanged. A crafted File can take 10 s and much memory for each Function, so many at once would be too much. One at a time means that a slow one holds up the next; its floor says that it is read, and the window goes on.

*Way back:* The sentences are one module in the app, the rule one method in the Core, the thread one line in the wire. Nothing is stored.

**Amended by D-183** (2026-12-28): a change that nothing drawn shows is said of a moved Function too.
