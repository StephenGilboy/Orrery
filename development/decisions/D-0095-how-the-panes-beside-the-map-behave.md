### D-95 How the panes beside the map behave [ENGINEERING 2026-12-25]

What the steps pane and the diff pane do where D-54, D-73, D-85 and the design page say nothing. Each is the plainest choice, for you to change once you have used the app.

**Keys.** With the focus anywhere in the steps pane, on a button too, Left and Right move between Steps, and Up, Down, Page Up and Page Down scroll the pane, where a long Narration can be. The list of Steps is one Tab stop, and a click on a row moves the Marker there. A click anywhere in a pane gives it the focus. In both panes Up and Down go by a few rows, and a page is the height of the pane less two rows. Another Step starts at the top. If a button goes away while it has the focus, the list or the diff gets it.

**One command at a time.** Until a command is answered the panes send no other, and a press in that time does nothing. It is a moment, but can be five seconds when something else holds the state file. An answer about another Pull request or another Step changes nothing.

**The bar** has a segment for each Step, filled when the Step is Understood. The list tells which Step you are on.

**The list** shows at most five Steps at once and follows the Marker. A row of code starts with the name of its Package, since the code of every Package has the same title.

**Line numbers.** One column: the number in the head, or in the base for a removed line.

**Characters that can't be drawn.** In both panes a character stands as its number, such as `[U+202E]`, if it is one of D-85's marks, a blank other than a space, or one that the fonts can't draw by itself, such as Chinese letters and most combining marks. The number is underlined and has a colour of its own, so the same letters in the text don't look like it. The accessibility tree has numbers for the marks and the blanks alone, and the real letters otherwise, and there a number can't be told from the same letters in the text.

**What the diff doesn't tell apart.** A tab is drawn as four spaces. If every line shown of a File ends the Windows way, with a carriage return, those aren't shown; if only some do, theirs are. Letters that look alike, such as `Ω` and the sign for ohm, look alike here too. The code font joins some signs, such as `!=`, into one shape, and the text font draws `->` and `=>` as arrows.

**The end of a File.** A last line without a newline says so in a line below it.

**Limits.** The window may stand still for a quarter of a second to work out the rows of a Step. The Files beyond what fits in that say that lines are missing, as they do beyond the limit of D-94. What is not in view is not in the accessibility tree, and a line there is cut at 10,000 letters.

Adds to D-54, D-73, D-85 and D-94.

*Why:* A Narration can have 4,000 characters, about twice what the pane holds, and no key reached the end of it. Two presses that are worked out from the same state would land on the same Step or take back what the first did. Egui draws one box for every letter that no font has, and nothing at all for some marks, so two different lines could look the same without a word. Two columns of numbers would leave a line of code less than the 58 characters of the design page.

*Way back:* All of it is in `app::panels`. Nothing is stored.

**Amended by D-182** (2026-12-28): another Step starts at its first note or where you left it, and not always at the top.

**Amended by D-200** (2026-12-29): the next command is sent too once the state shows what the last one did.
