---
id: FU-0110
picked_up_by: "CORE-0012"
status: "done: CORE-0012 (D-161)"
---

A View can name a step inside a Function by the Function's id and an `InnerPath`: one or more numbers from 1, written `3.1` (D-142). CORE-0015 doesn't say what the numbers count, because the matched list of steps isn't there yet.

CORE-0012 says it, so that a path names one step of the list matched from two Commits, whether the step is in the condition of a diamond, in one of its ways or in a closure. Its id of a step then is a `MapPlace`, or gives one. If a path of numbers can't do that, the text in D-142 changes with a new decision, before SVC-0011 lets anything store a Tour.

What settles it: CORE-0012 has a test that takes every step of a matched list to its place and back.
