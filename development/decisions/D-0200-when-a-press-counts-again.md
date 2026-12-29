### D-200 When a press counts again [ENGINEERING 2026-12-29]

D-95 has one command at a time: until it is answered, the panes send no other. Now they also send the next one once the state shows what the last one did: the Marker is on that Step, or the Step is Understood, or isn't any more.

Each command has a number, which its answer carries. An answer to any but the last command sent changes nothing: not the wait, not where the diff is going, not the refusal that is shown. Panes that were just opened have sent none, so no answer that others waited for counts for them.

It amends D-95.

*Why:* The service wakes the window with what a command did a moment before the answer is there. A press on `Next step` in that moment, right after `Understood 2 of 3` had appeared, did nothing and said nothing (FU-0186). What D-95 wants is that no press is worked out from an old state, and by then the state is the new one.

*Way back:* `Sent` in `app::panels`, and a count in `app::wire`. Nothing is stored.
