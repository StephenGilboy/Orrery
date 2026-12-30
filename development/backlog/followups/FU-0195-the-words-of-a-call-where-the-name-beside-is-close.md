---
id: FU-0195
picked_up_by: ""
status: "open"
---

Where a call leads and whether it can end in a step stand below the step's name if both find room as one rectangle, as wide as the widest row (D-203). The review of the first part of APP-0035 found that this leaves words out which have room: on the map of `readR2` the loop `do … while` has no `can end inside`, since the rectangle meets the name beside it by 4 points, and that name ends above where the words would stand.

It waits because the sign on the step and the words below the map say it anyway.

What would settle it: the rows of the words look for room apart from those of the name. `crates/app/src/zoom/names.rs`, `with_words`, has the place. The next story that changes the names of parts can take it.
