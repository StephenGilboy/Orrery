### D-85 What the map shows beside its Blocks [ENGINEERING 2026-12-25]

**The first camera** has the whole Scene in the pane, and stands six map widths away. In a larger Scene it is never nearer than four times the way from the middle of the Scene to its farthest corner, so that nothing is behind it. From there it goes twice as far back for as long as a sheet covers part of a Block on a lower Plate.

**Labels** are 11 points high, or 10, 9 or 8 if they fit only then. One that doesn't fit its Block at 8 is left out. A removed Block has “removed” on a line of its own above its name, on every Plate, also above a name on two lines.

**The selection.** The selected Block has a white line around its own outline. A click selects. Return or a double click activates the selected Block. Up and Down go to the nearest row that has a Block, and there to the nearest one, the left one of two. Page Up and Page Down pass over a Plate with no Block. When the Marker moves, the selection goes to the first Files Block of the new Step, unless it is on one of that Step's already.

**The Marker.** Each Files Block of the current Step carries the Step's number on its corner.

**Empty.** A Plate with no Block has `NONE` after its name. With nothing selected the text below the map is “Nothing is selected”.

**The accessibility tree.** The map is one list with one Tab stop. In it each Plate is a group, and one with no Block is called, for example, `Functions: none`. The words for each state are in `development/design/pull-request-view.md`.

**Marks in names.** A control character, a line separator or a character that can't be seen or that steers text stands as `�` on a Block, and as its number, such as `[U+202E]`, below the map and in the tree.

**Turning and zooming** are a story of their own, APP-0007, right after APP-0002. That makes forty-one.

Adds to D-54, D-70 and D-73, and settles what D-70 left to APP-0002.

*Why:* D-70 left the word “removed” open, and D-54 how the camera, the empty states and a moving Marker behave. The Glossary promises the Marker on the map and nothing said how. If a moved Marker always took the selection to the Step's first File, Return on another File of that Step would leave the File you had just chosen. Three lines at 11 points don't fit a File's Block in #565; at 8 or 9 they do, and the full name is one key away. The threat model leaves marks that turn text around to whoever shows a name. With turning and zooming in it, APP-0002 needed more than three pull requests.

*Way back:* Change it here. Nothing of it is stored.
