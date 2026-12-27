---
id: FU-0138
picked_up_by: "SVC-0013"
status: "open"
---

An unchanged line that several `Lines` have in common is in the diff once under each change that one of them stands under (D-153). It can be context of the change above it and of the one below as well. So with eight Annotations it is there ten times at most, and with 100 Questions 102 times.

A File may have one line of nearly 2 MB. `diff_by_change` makes all the runs of a File and only then counts what they take against its limit (D-94), so 100 crafted Questions could take about 200 MB for a moment. Eight Annotations take about 20 MB, which is why it waits.

What settles it: SVC-0013, the first to hand Questions in, measures it, and counts before the lines are copied if it is too much.
