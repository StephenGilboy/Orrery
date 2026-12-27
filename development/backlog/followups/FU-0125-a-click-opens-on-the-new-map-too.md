---
id: FU-0125
picked_up_by: "APP-0021"
status: "done: APP-0021"
---

Since APP-0026 a click on a folded Function or File of the current Step on Strata opens it in the diff, and its lines come to the top (D-152). Return does the same, and moving the selection with the arrows opens nothing. APP-0021's acceptance says only that going into a File or a Function brings its lines to the top, and says nothing of a folded one.

What settles it: APP-0021 has D-152 among its decisions, and on the new map a click that goes into a folded Function of the current Step opens its change and its File, one that goes into a folded File opens the File and leaves its changes as they were, and moving the selection with the keys opens neither. `Panes::open` does the opening for both maps.
