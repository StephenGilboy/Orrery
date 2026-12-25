---
id: FU-0049
picked_up_by: "APP-0007"
status: "done: APP-0007"
---

A name is laid out for an upright rectangle as wide and as deep as the top of its Block (`room_on` in `crates/app/src/strata/labels.rs`). The camera is turned, so the top is slanted, and the ends of the longest names lie on the outline. At 5 degrees that is a few pixels in the image of #565. APP-0007 lets the camera turn to 45 degrees, where a name would hang over the edge.

So APP-0007 measures the room on the slanted top. Doing it for 5 degrees alone would leave out the names of removed Files and Functions in #565, which just fit at 8 points, so it has to say what gives: a name that touches the outline a little, or one that goes.
