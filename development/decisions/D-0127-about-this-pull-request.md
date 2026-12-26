### D-127 About this pull request [ENGINEERING 2026-12-26]

The window shows the title and the description of a Pull request by itself, without Claude. They come from the message of the Commit, so nothing is fetched.

**The view** is called `About this pull request`. It has the room of the map and the diff; the steps pane stays beside it. In a column of at most 760 stand, from the top:

1. the whole title
2. one line of totals, such as `5 files, +113 −5: 1 of code, 2 of tests, 2 of paper trail`. A Kind with no File isn't named
3. what stands before the first heading of the message, and then its sections in the order of the message, each under its heading
4. the button `Go to step 1`, with the number of the Step that the Marker is on

`Security`, `Tests` and `Reviews` are folded: a row with an arrow and the heading, which a click, Space or Return opens. All other text is open.

**When it is there.** A Pull request with a description opens with it, as long as no Step is Understood. The button `About this pull request`, under the title in the steps pane, shows it at any time. It goes away with that same button, with `Go to step 1`, with Escape, with a click on any Step in the list, the current one too, and whenever the Marker moves, whoever moves it. Nothing about it is stored.

**The buttons below the steps** while it is there: `Next step` is `Go to step 1` too, and Right does the same. `Back` and `Understood` are dim, and Left does nothing. So you never pass a Step, or mark it, without having seen its diff (D-106).

**The steps pane** loses the three tiles and the line of totals, which are in the view now. So an explanation starts about 80 points higher, with the row of the new button counted.

**The text** is drawn with the marks of D-126, but for this:

- The first line is no headline. A line that would be one is a label.
- Lines that follow each other are one paragraph, or one item, and the break between them is a blank, because a message has a break after some 72 letters. A break stays before an item, a label and a block, at a line that starts with four blanks or a tab and is no item, and in a paragraph of which every line starts with one word and a colon, such as `Co-Authored-By: `.
- At most 100,000 characters are drawn. Under the last stands how many are missing.

It is text from the Repository. Nothing in it can be pressed, and characters that can't be seen or that turn text around stand as their numbers (D-95).

**Without a description** the view says `This pull request has no description.` and is not shown by itself.

Changes the design page, where the tiles and the totals stand in the steps pane. Adds to D-95 and D-106.

*Why:* “I'd like a way to review the PR title and description without asking Claude.” All of it was read already and only the title was shown. Of 618 merged pull requests of Polyphony none has an empty message, half have more than 64 lines and one in ten more than 241, so it needs a wide column of its own, with the parts that are mostly for the record folded.

What this can't do: show a description that the merge didn't copy into the Commit, the whole of a title that GitHub cut with `...` (131 of the 618), or a pull request that is still open. All three need GitHub, which is open question 5.

*Way back:* One view in `app` and a button. The service gives what it gave before.
