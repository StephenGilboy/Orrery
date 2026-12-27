---
id: FU-0114
picked_up_by: "APP-0024"
status: "open"
---

A stored Tour that can't be read is passed over and counted with the marks, Narrations and Marker moves (`StoredEvents::unreadable_others`, STO-0003). The window's sentence for them, in `crates/app/src/shell/words.rs`, says "marks, explanations or moves between steps", and the comment on `OpenWarning::EventsUnreadable` in `crates/service/src/open/slots.rs` names the same three. Neither names a Tour. Nothing stores one before SVC-0011.

What settles it: the sentence is true when what can't be read is a Tour, and the comment names it.
