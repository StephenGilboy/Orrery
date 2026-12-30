---
id: FU-0188
picked_up_by: ""
status: "open"
---

Two things that follow D-119 and read badly. PLAT-0010 found them by hand in Polyphony's #538. The Orchestrator ruled on Dec 29, 2026, that the rule stays for both.

1. **Nothing shows which steps are in a `try`.** In `refill` the diamond `try` stands behind the steps that are in it, since that is the order of the run. The reader sees that something can go to the catch, and not from where. The plan of APP-0035 found that the window can't say it: nothing in the answer tells which steps those are, neither their numbers nor their lines, since only the `catch` is the diamond's own text. It takes a field from the Indexer, for each step the `try` that catches for it, and its place in the comparison of two Commits. With that the map could say `can go to the catch` below such a step.
2. **A call that only reads something is left out, though its value is used.** `const now = k.now()` is the first line of `startEnrolment`, and nearly every later step uses `now`. The call is only in the list of what was left out. To draw every such call whose value is kept would bring back most of what D-119 leaves out. If the walk through one Function shows that Stephen misses it, ask them then, with `startEnrolment` as the example.
