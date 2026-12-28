---
id: FU-0161
picked_up_by: ""
status: "open"
---

A `?` around something that is no step stands in the text of none: `let y = x?;`, `y?;`, `unsafe { f(1) }?;` (D-131, 8 and 10). So the call can end there, and nothing on the map says it: a loop with only that in it has neither `can end here` nor `can end inside`.

It follows from what counts as a step (D-119): what only names a value is none.

What would settle it: whether anyone misses it when a value is followed (APP-0034). If so, a Function and each floor could say that the call can end between two of its steps, or a `?` on a bare name could be a step of its own.
