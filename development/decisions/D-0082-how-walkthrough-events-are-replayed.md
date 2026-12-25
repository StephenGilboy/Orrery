### D-82 How Walkthrough events are replayed [ENGINEERING 2026-12-25]

**The fold takes any list and never fails.** It goes by the order of the list and never by the times, since a clock can be set back. What stands before the first Opened counts for nothing. A mark or a Narration for a Step that isn't there does nothing, and a Marker move to one puts the Marker on Step 1, as when its Step is gone (D-49).

**Each event but an Opened has a subject:** the Marker, the Understood mark of one Step, or the Narration of one Step. It replaces every earlier event of the same subject in the same Pull request (D-50). A subject has one text form, `marker`, `understood:<key>` or `narration:<key>`, so the store can keep it beside the event and remove by it, with no rule of its own.

**Narration** has 1 to 4,000 characters and is kept as it was given. Text of nothing but white space and control characters is empty. The writer's name loses its control characters, Unicode's twelve bidirectional controls and the line and paragraph separators, and is then cut to 100 characters. If nothing but blanks is left, the Narration has no name. The flag that says it was generated is stored with it and can't be false.

An event is stored as JSON, read through the same checks as every type of the model (D-66).

Adds to D-49, D-50 and D-66.

*Why:* The state file is never rebuilt, so an error for one odd event would close a Pull request to you for good. If a wrong Marker move were passed over, taking out the right one that it replaced would change the state. Settling its own subject, whatever came before, is what makes it safe to drop the earlier ones. A name could otherwise turn the “generated” label beside it back to front.

*Way back:* The fold can change in `core::walk` alone. The JSON of an event and the text of a subject need a migration of the state file.
