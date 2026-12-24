### D-73 One change at a time [ENGINEERING 2026-12-24]

You can show or hide each change of the Step you are reading. A change here is a Function change, or the changed lines of one File that lie outside every Function. It has no id of its own: it goes by the id of the Functions Block, or of the Files Block for the lines outside (D-61), so the diff and the map mean the same thing by it.

**In the diff pane.** Each File's path has its changes under it, each with a checkbox, its name, what happened to it and its lines, such as “body changed, +3 −8”. The lines outside are called “Outside any function”, or “All of this file” if no Function of the File changed, and show only their lines. A bar above, which does not scroll away, says “Showing 1 of 2 changes” and has the buttons “Previous change”, “Next change” and “Show all” and a checkbox “Whole file”. Next change shows only the one after the only one shown, and the first if any other number is shown. Previous change goes the other way, and starts at the last. At either end nothing happens. A Step with fewer than two changes has only “Whole file”, and nothing in it can be hidden.

**On the map.** Space on a Functions Block of the current Step hides or shows it. A hidden Block keeps its place and height, loses the colours of a change and says “hidden”. A removed one stays without a fill and says “removed, hidden”. Files and Packages Blocks, and the Functions of other Steps, stay as they are.

**What a hidden change looks like in the diff.** Its removed lines are gone, and its added ones look like unchanged code. Context is picked after that, so a stretch where every change is hidden goes too. Whole file shows every line of the File instead of three around each change. A File with every change hidden shows no lines either way, so with one change shown, Whole file is that File with only that change marked. The Core makes these lines; the window only says what is hidden.

**How long it lasts.** The window alone holds it, as it holds which Block is selected: it is a way of looking and changes no fact. Going to another Step or opening a Pull request, whoever does it, shows everything again, and nothing is stored. “Whole file” stays as it was set until the window closes. The Narrator is always given every change, with three lines of context, and can neither see nor set what is hidden.

Slice 1a gains two stories for this, CORE-0009 and APP-0006, and CORE-0008 for D-70, which makes forty. Adds to D-15 and D-54, and amends D-40. APP-0006 comes after APP-0004, since it changes the panes that story puts together.

*Why:* Stephen asked for it on Dec 24, 2026, on seeing the map with real names: to switch the changed functions on and off, read a single change at a time and scroll through the file. In #565 the diff of the code File has five separate places, two in one Function and three in the other, and only the other behaves differently. With checkboxes alone, reading eight changes one by one takes two presses for each, so there is a button that does both. D-15 promises that no Hunk is left out in silence: the bar that always gives the count keeps that promise, and so does showing everything again at each Step, since you mark a Step Understood and not a change. No requirement changes.

*Way back:* Leave APP-0006 out. The query with nothing hidden gives what it gave before.
