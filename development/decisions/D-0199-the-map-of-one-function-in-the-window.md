### D-199 The map of one Function in the window [ENGINEERING 2026-12-29]

What D-182 and D-189 leave open for the map that opens from a Function in the list or in the diff:

1. **Each opening is a new one.** The map stands in front of the Function, with nothing selected. It shows After, or Before if only the base has the Function. That is so for the one that was open last too.
2. **How far out and to the side it goes.** At size *s* the floor of the Function is *s* times as large as where it fits the pane. *s* is never less than 1, and the middle of the pane is at least 1/(2*s*) of the floor's width from its left and right edges, and as much of its depth from its back and front. So at the farthest there is nothing to drag. The limits of D-150 are for the map of the System alone.
3. **Escape and `0`.** In a step Escape goes out one floor. On the Function's own floor it goes back to the list, but only on a new press: a held key stops at the floor. `0` goes in front of the Function, and moves a followed value only from inside a step.
4. **Nothing on this map leads the diff**, Space does nothing, and no pin is grey. Nothing outside the Function can be gone into or selected. Where the row above the map is too long, `…` stands after the Function's name. `Go to step N` stays below the map.
5. **The button** says `Open its map`, and `Map` in a list narrower than 480 and in a diff narrower than 400. A reader hears `Open the map of publishing`, and the pointer shows `Open its map (M)`. In the list it stands at the right end of the row after the lines, with `Go to step 2` left of it, which is `Step 2` in a list narrower than 480. What gives way is as in D-188 point 5, counted with the buttons there. In the diff it stands before the lines of the change, and the name wraps in what is left. Tab reaches it after the arrow of its row in the diff, and in the list after the list, for the selected row alone. `M` counts with the focus on the list, for the selected Function, and in the diff on the arrow or the button of a change. A held `M` counts once. The line with the keys names `M`, shortened where it doesn't fit.
6. **On the way back** the focus is on the list, and the row of the map's Function is selected and in view. What is closed around it opens, and nothing else changes. That is no opening of yours, so it closes when another Step comes (D-188 point 7). If it has no row, the nearest one is selected.
7. **The button of the diff while a map is there** puts its Function in the place of the one that was open. The diff stays at the same line, also if the change was only partly in view.
8. **What was cut in the list** stands whole at the pointer: a row, a heading, and `Not touched: …`. For who uses keys alone it stands beside the selected row, while the list has the focus, a key selected the row, and something in it or in the heading of its folder is cut. `Not touched: …` has nothing for keys, as there is nothing to do with such a Package.

It amends D-150, D-158, D-182 and D-188 points 5 and 10.

*Why:* You leave the text for a moment and want to be back where you were. A map with one Function has no use for what is around it, and an end that you can drag past shows nothing. A held Escape would take the map away that you only wanted to go up in.

*Way back:* All of it is in `app::zoom`, `app::touched`, `app::panels` and `app::shell::window`. Nothing is stored. The map of the System is still in `app::zoom`, for the Tours.
