---
id: FU-0180
picked_up_by: ""
status: "open"
---

In the list of what was touched, `Go to step N` stands on the selected row, also when that row is scrolled out of view (`crates/app/src/touched/list.rs`, `show_rows`). Tab then goes to a button that can't be seen, and Return presses it. The second code review of #259 found it: in a pane 90 high, with a File of another Step selected and scrolled away with the wheel.

Bringing the row into view when its button gets the focus, with a test, closes it.
