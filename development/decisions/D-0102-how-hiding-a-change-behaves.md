### D-102 How hiding a change behaves [ENGINEERING 2026-12-25]

What the window does where D-73 and the design page say nothing. Each is the plainest choice, for you to change once you have used the app.

**Until the lines are there.** A checkbox follows your press at once. The lines of the choice before stay until the new ones come, and until then the bar says `Reading the diff` and not how many changes are shown. An answer counts if it is to what was asked for last and that isn't answered yet.

**The bar.** `Previous change`, `Next change` and `Show all` are dim where they do nothing, and keep the focus. What doesn't fit in a row goes to one of its own.

**Pressing.** A click anywhere on the row of a change switches it. On a checkbox and a button of the bar Return does what Space does. Space held down counts once, here and on the map.

**The focus** goes from the pane to `Show all`, `Previous change`, `Next change`, `Whole file` and then the checkboxes, in the order they stand in. On another Step it stays on the bar if that is still there; a checkbox gives it to the pane.

**Your place in the diff.** What you go to stands at the top of the pane, or as near to it as the pane scrolls. In a diff that fits in the pane nothing moves, so the checkboxes stay in view. The line at the top is remembered until you scroll. So `Whole file` off and on again leads back to it, and hiding a change and showing it again does too, but for a line that isn't at the top when you press its checkbox (D-108). After `Next change` it is the first line of the change, so `Whole file` shows that line with the File around it.

**How long it lasts.** What is hidden stays when you go to the list and come back to the same Pull request. Opening that one again shows everything. `Whole file` stays on for the next Pull request too, also in another Repository.

**On the map.** A hidden change has no entry in the legend, since its Block says `hidden` itself. Below the map the name of the Plate stands before the name of the selected Block, such as `Functions: claims_for_call, doc comment changed, hidden`, and stays when that is cut.

Adds to D-73, D-85, D-95 and D-97.

*Why:* A bar that counts what isn't on screen yet could call a part the whole. Free room below the last row would bring every line to the top, but scroll the checkboxes away in a diff that fits, as each single change of #565 does. From nearest and on a turned map nothing else says which Plate you are on (FU-0053).

*Way back:* All of it is in `app`. Nothing is stored.
