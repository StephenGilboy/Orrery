---
id: FU-0160
picked_up_by: ""
status: "open"
---

In Rust's `try { … }` a `?` leaves that block and not the call. Orrery reads it as if the block weren't there (D-179, 7), so a step in one says that the call can end there, and what is behind the block isn't linked to what the block gave before the `?`.

The block isn't in stable Rust, and Polyphony has none.

What would settle it: `is_left_alone` and `names.rs` know the block as something that a `?` leaves and a `return` doesn't, with `Leaves::Block`. To be picked up once `try` blocks are stable, or if a Repository has one.
