### D-182 From the diff to a Function's map, and notes that start at the first [ENGINEERING 2026-12-28]

**The way to the map.** The row of a Function in the diff, and in the list of D-181, has a button at its right, `Open its map`. The key `M` does the same while the row has the focus. A click on the rest of the row does what it did before.

- The map takes the room of the list and stands in front of that Function's own floor. The diff stays where it is, and the focus goes to the map.
- A Function that only the base has opens with Before.
- The button is there for every Function change, and not on the rows for lines outside functions, for the test cases of TypeScript, which are callbacks without a name and so no Function (D-83), or on notes. Whether a Function can be taken apart is known only once it is asked for. If it can't, its floor says why (D-176).
- **Back** to the list go `Escape` on the Function's own floor and a button at the left of the row above the map, `What was touched`. The row of the Function is then selected and in view, and what was open in the list still is. In a step, `Escape` goes out one floor, as today.
- This map is of one Function. Zooming out ends where its floor fits the pane, and `0` goes there. No File is drawn around it.
- An open map stays when the Marker moves, as in D-158, and also when you press `Next change`, where D-158 moved it into the Function of that change. Back in the list the Function of the map is selected, and the mark of D-181 is at the change that the diff was last led to.

**Notes start at the first.** They keep their numbers, which are the order in which the code runs, and stand at their lines.

- **The first time you go to a Step** since the Pull request was opened, and it has notes, the diff opens with note 1 at the top, as `Go through the code` would bring it, but you aren't at it: no lines are lit and the focus stays where it was. If something led you to a place, such as `Go to step N`, the diff opens there instead. It counts as the first time all the same.
- **When you come back** to a Step, it opens where you left it: the same line or note at the top, and you are at the note you were at. What was folded is open again, as today. That is kept while the Pull request is open and isn't stored. If the line or the note is gone, D-102 and D-167 say what stands there.
- A Step without notes opens at its first line the first time, and where you left it after that.
- Notes that come while you are in the Step move nothing (D-167).
- **Until you have been at a note** of this Step, the one button of every note is `Start at 1 of 7`, and it goes to note 1. If there is only one note it is `Start here`. After that it is `Go on from here`, as today.
- **At the last note** `Next` is `Back to 1`, and it isn't dim. `Go through the code` goes to note 1 as before.

Changes D-153 and D-167, where `Next` ends at the last note and every note that you aren't at has `Go on from here`; D-95, where another Step always starts at the top; D-158 for `Next change`, and D-150 for the row above the map, `0`, Escape and zooming out.

*Why:* In #710 note 7 stands at the top of the first File. Stephen started there and “was lost at how to move to the next item until I realized order was based on position in the file”. Numbering the notes by their place would give up the order in which the code runs, which is what helped at two walks, and the numbers would no longer be those of what Claude wrote. Opening at note 1 each time would throw away your place when you look something up in another Step. There was no way from a function in the diff to its map but to find it on the big one.

Nobody has tried the notes this way yet. It comes from the trouble of one reader.

*Way back:* All of it is in `app`, and nothing is stored.

**Amended by D-199** (2026-12-29): a held Escape stops at the Function's floor, and the words and places of the button.
