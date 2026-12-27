---
id: FU-0133
picked_up_by: ""
status: "open"
---

On the map the pin of a change that you folded is grey, and otherwise it is orange (D-138). Both are filled and have the same number, and one is about as bright as the other (1.2 to 1). So somebody who doesn't tell the two colours apart has only the words, `folded` below the map and for a screen reader. The old map wrote `folded` on the box. The last code review of APP-0021 found it.

It waits because D-138 has the grey, and how the pin looks is Stephen's to judge. `crates/app/tests/snapshots/shell/window.png` has both.

What settles it: Stephen sees the two side by side and says whether the grey one needs a second sign, such as no number or a line through its head.

For whoever is in `crates/service/tests/queries.rs` next: two tests there ask for `world()` twice in a row, since one of the two calls was for the old map. The second can go.
