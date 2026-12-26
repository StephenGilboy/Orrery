### D-118 The bar above the diff names the change that is shown, or else what is selected [ENGINEERING 2026-12-26]

The row under the buttons of the bar above the diff names one thing (D-112). If exactly one change is shown, it is that one. Otherwise it is the Function or the File of the current Step that is selected on the map, a File by its path and a hidden Function too. Otherwise it is empty.

A screen reader says the first by itself when it changes, but not the second.

Changes D-112, where the row was empty with none or several changes shown. Adds to D-111.

*Why:* With one change shown, every changed line in the diff is one of its lines, whatever you select, so its name is the true one. With several shown, the diff goes to what you select, but the row of a Function then stands just above the pane, so nothing on screen says whose lines these are. Naming both would need a second row, or a sentence that says which is which. `Next change` selects what it shows, so the two mostly agree. A selection comes from the map, whose own words a screen reader says already, and twice would be too much.

*Way back:* One condition in `panels/bar.rs`. Nothing is stored.
