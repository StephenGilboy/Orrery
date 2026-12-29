### D-195 A loop speaks of its steps too [ENGINEERING 2026-12-29]

The card at a loop that you clicked, and that is no stop, says `no step in it uses slug`, as at a decision (D-194), and not `doesn't use slug`. At every other step `doesn't use slug` stays.

It amends D-194.

*Why:* What a loop does isn't counted as the loop's own code (D-119). In `for (const r of rows) { if (r) { return slug; } }` no step uses `slug`, and yet the loop does. The reviewer of the first part of APP-0034 found it. A step that is given a closure needs no such words: its closures count as its code, so one that only gives `slug` back makes the step a stop.

*Way back:* One condition in `follow/card.rs`.
