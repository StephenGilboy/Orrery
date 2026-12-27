### D-152 A click on the map opens what is folded [ENGINEERING 2026-12-27]

A click is for reading: what you click on the map is open in the diff, with its lines in view.

**A Function** of the current Step that is folded opens, with its File if that is folded too, and its first line comes to the top. Every other change stays as it was by itself. So if you folded the File with everything in it open, its other changes are open again with it, as with Space, and after `Fold all` they stay folded.

**A File** of the current Step that is folded opens, and its path comes to the top. Its changes are folded or open as they were, so after `Fold all` you see the list of them. If its only change is `All of this file`, its lines are there, since the two fold as one.

**Return** does the same with what is selected, so that it can be done without a mouse. A click or Return on what is open folds nothing. Space folds a Function and opens it again, as before.

**The arrows, Page Up and Page Down** move the selection and open nothing. The row of a folded Function comes to the top, or the path of its File. You pass over many Blocks on the way to one, and each would undo what you folded.

**A Package, or a Block of another Step**, opens nothing when it is clicked. Return or a double click on a File or a Function of another Step goes there, where everything is open.

`Next change` and `Previous change` do as before. With `Whole file` on, the lines of what you opened are read first, and then the diff goes to them.

Changes D-111, where a hidden change stayed hidden however it was selected, and D-130, where nothing opened when you selected it on the map. Of D-148 it changes when the path of a folded File is marked as selected on the map: a click on a Function in it opens the File, so the path has the mark only after an arrow key or if you fold the File afterwards.

*Why:* Stephen, after he used the folding for the first time: “I think when I click on a folded fuction I'd want it to select and unfold in the text view pane.” In his window the Function was selected on the map and its row had the bar, and he still had to click a second time to read it. That a File does the same, that Return does, and that the arrows don't, are our choices.

*Way back:* `Panes::open` in `app::panels` is the only place that opens. If the window and `Panes::go_to` call `Panes::select` in place of it, a click and Return select as before. Nothing is stored.
