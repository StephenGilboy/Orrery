### D-128 Problems stand only where they matter [ENGINEERING 2026-12-26]

The button `5 problems in the repository` goes away. What Orrery couldn't read is said where it changes what you see, in a sentence that says what is missing and what is not. All of it stays in the diagnostics.

| What couldn't be read | Where it is said | Words |
| --- | --- | --- |
| Part of the code of a File in this Pull request, in the base or the head | In the diff, under the path of that File | `Orrery couldn't read all of this file's code, so a function may be missing on the map.` And after it, if the diff has all lines of the File, those you folded or hid included: `Every changed line is here.` |
| A File whose name Orrery refuses, and which isn't the same in base and head, so that a change is missing from the diff | In the steps pane, under the title | `Some changed files have names that Orrery can't show, so they are missing here.` |
| Whether Files were moved, because the search was cut short | The same | `Some moved files may stand here as one deleted and one new.` |
| Anything else, such as code in a File that this Pull request doesn't touch, or a refused name whose File is the same in both | Only in the diagnostics | |

None of them is in the colour of an alarm, and none is a button.

**In the diagnostics** stands above the list, if it has anything: `Orrery couldn't read these. There is nothing for you to do: the pull request is fine, but the map may lack a function.` If the second or the third row of the table is so, their sentences stand there in place of the second half, after `There is nothing for you to do.`

The service says which of these is so. Neither it nor the window finds that out from the words of a problem.

Amends D-44, which had the window show the number of problems beside the step list, D-103 and D-112.

*Why:* “I don't know what "5 problems in this repository" means. When it opens up the Diagnostics screen I still don't know what I'm supposed to do about the problems.” In #565 the five are five test files of Polyphony with newer TypeScript than our parser knows (FU-0038). Nothing is wrong with them, #565 changes one of the five, and its diff is complete. So the button counted, on every pull request, something that is Orrery's to mend. The promise of D-15 and D-44, that nothing is left out in silence, is kept: what is missing from the diff is said beside it.

*Way back:* The service keeps the whole list as before.
