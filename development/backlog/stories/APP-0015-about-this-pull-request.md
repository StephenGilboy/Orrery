---
id: APP-0015
context: app
epic: APP
title: About this pull request
status: done
type: shell
wave: 17
branch: story/APP-0015-about-this-pull-request
model_tier: mid
paths:
  - "crates/app/src/panels/**"
  - "crates/app/src/shell/**"
  - "crates/app/src/look/**"
  - "crates/app/tests/**"
  - development/design/pull-request-view.md
  - development/review/abuse-cases.md
depends_on: [APP-0014]
decisions: [D-54, D-85, D-95, D-97, D-106, D-126, D-127, D-132, D-141]
blocked_by_oq: []
acceptance:
  - "A Pull request with a description and no Step Understood opens with the view of D-127 in the room of the map and the diff, with the whole title, the line of totals, the text and the button. With a Step Understood it opens as before, and so does one without a description"
  - "The title is whole however long it is, up to the 1,000 characters that git gives. The totals leave out a Kind with no File. The text before the first heading has no heading over it, and a message in no known shape is all there"
  - "Security, Tests and Reviews are folded at first and open and fold by a click, Space and Return; a key that is held down counts once. The accessibility tree says of each whether it is open"
  - "The button About this pull request shows the view and puts it away. Go to step N, Escape, wherever the focus is in the window, a click on any row of the list of Steps, the current one too, and any move of the Marker, by you or by Claude, put it away and show the map and the diff as they were left. The focus goes to the list of Steps from the button in the view, and stays where it is if it isn't in the view"
  - "While the view is there the main button below the steps says Go to step N and does that, as Right does, which counts once while it is held down, and Back, Understood and Left do nothing. The first press of it from the view of a new Pull request shows Step 1 and not Step 2, and with the Marker on Step 2 and nothing Understood N is 2"
  - "Lines of a paragraph and of an item are joined by one blank. A break stays in each of the cases that D-127 names, each with a test, and in a block"
  - "A message of more than 100,000 characters shows the first 100,000, and under them how many are missing. Folded sections count, blank lines at the end of a section don't"
  - "Without a description the view, asked for with the button, says This pull request has no description."
  - "The steps pane has no tiles and no totals, and the row of the new button takes no more than 36 of the room that they leave"
  - "The view scrolls by the wheel and by Up, Down, Page Up and Page Down with the focus in it, to its end at every size that the window can have"
security:
  - "Given a message with links, pictures, HTML and our own words such as Go to step 1, when the view is shown, then nothing in the text can be pressed or gets the focus"
  - "Given a title and a message with marks that turn text around or can't be seen, when the view is shown, then each stands as its number (D-95), in the accessibility tree too"
  - "Given the longest message that can be opened (D-94) and one line of 100,000 characters, when the view is shown and scrolled, then no frame lays the whole text out again, counted in the test"
tasks:
  - "First pull request: the view, its button, all that shows it and puts it away, and the steps pane without the tiles"
  - "Second pull request: the message with its lines joined, the sections that fold, the design page and the stored images"
---

## Intent
Stephen can read what a pull request says of itself before he walks it, without asking Claude and without GitHub.

## Interface
`Summary.message` from the service has the title, the number and the sections already, so nothing below `app` changes.

## Notes
- [The mock-up](../../design/window-after-the-walk.png) shows the view for #312 of Polyphony. D-127 counts where they differ.
- The headings are those of `git::commits::Heading`; no word is compared in the window.
- `write_summary` in `panels/steps.rs` draws the tiles and the totals today. The problems button goes with APP-0016, not here; until then it stays under the title.
- Between the two the Marker can move while the view is there because Claude moved it (D-106). The window follows it then as at any other time.
- FU-0066 is about the room in the steps pane. See whether it is settled with this.

## Out of scope
Anything from GitHub: a description that isn't in the Commit, titles that GitHub cut, pull requests that are open (open question 5). A summary by Claude in the view.
