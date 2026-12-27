### D-141 The view of a description at its edges [ENGINEERING 2026-12-27]

What the view `About this pull request` does where D-127 says nothing, or not enough to build it.

**The text**
- **Joining.** The blanks at the end of a line and at the start of the one that goes on from it go, and one blank takes the place of the break. The second line of an item is mostly indented.
- **Pairs of marks** are read after the lines are joined, so `` `a long `` and `` name` `` on two lines are one piece of code. A label is one only as it was typed, on one line.
- **What was typed as code stays so.** A line that starts with four blanks or a tab stands by itself: the break after it stays too. So does the first line of a block that has no end or no line in it.
- **One word and a colon.** The word has no blank in it, and after the colon comes a blank or the end of the line. All lines of a paragraph must be so, up to the next before which a break stays, and it is never asked of an item. So a sentence with a line that starts with `Note: ` is joined.
- **A mark with nothing after it** is text (D-132), and the next line goes on from it as from any text.
- **The limit** of 100,000 characters counts the text of all sections in their order, folded ones too, without the blank lines at the end of each. The heading of a section of which nothing is left isn't shown. Under the last stands `1 more character is not shown.` or `12,345 more characters are not shown.`
- **A heading with no text** under it is shown and has no arrow. A message of headings alone is a description.

**Presses and keys**
- **A press** is about what was drawn when it began. If the view has come or gone since, the buttons that depend on it do nothing, and Left and Right neither. So whoever moves the Marker meanwhile, a press on `Go to step 1` never turns into `Next step`.
- **Right** that put the view away does nothing more until it is let go.
- **Escape** counts wherever the focus is in the window, on its first press only, and leaves the focus where it is. Without the view it does what it did.
- **In the view** Up, Down, Page Up and Page Down scroll as in the diff. The view is one stop for Tab, after the buttons of the steps, and what can be pressed in it comes after it.
- **In a narrow pane** the three buttons below the steps get less room around their words when `Go to step 23` needs it.

**What stays.** What you folded and how far you scrolled, while the Pull request is open in the window.

**Time.** The first frame of a crafted message can take half a second, where D-95 allows a quarter for the rows of a Step. It takes 100,000 marks that turn text around, each written as its number. It takes it again at another width and each time the view comes back, because egui forgets a text that one frame didn't ask for. 100,000 letters of any other text took about 50 ms.

Adds to D-95, D-106, D-127 and D-132.

*Why:* The marks of a message follow Markdown where that costs nothing. The rule for presses is that of D-106 for `Understood`: the Narrator can move the Marker at any moment, and you never pass a Step without having seen its diff.

*Way back:* `about.rs`, `marks.rs` and `steps.rs` in `app::panels`. Nothing is stored.
