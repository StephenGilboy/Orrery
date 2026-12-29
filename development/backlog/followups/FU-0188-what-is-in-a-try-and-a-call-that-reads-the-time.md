---
id: FU-0188
picked_up_by: "APP-0035"
status: "open"
---

Two things that follow D-119 and read badly. PLAT-0010 found them by hand in Polyphony's #538. The Orchestrator ruled on Dec 29, 2026, that the rule stays for both.

1. **Nothing shows which steps are in a `try`.** In `refill` the diamond `try` stands behind the steps that are in it, since that is the order of the run. The reader sees that something can go to the catch, and not from where. This is for the plan of APP-0035, which shows where a call can end: it says how the window shows which steps a `try` holds, or why it doesn't.
2. **A call that only reads something is left out, though its value is used.** `const now = k.now()` is the first line of `startEnrolment`, and nearly every later step uses `now`. The call is only in the list of what was left out. To draw every such call whose value is kept would bring back most of what D-119 leaves out. If the walk through one Function shows that Stephen misses it, ask them then, with `startEnrolment` as the example.
