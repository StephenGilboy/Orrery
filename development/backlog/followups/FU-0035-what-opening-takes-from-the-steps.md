---
id: FU-0035
picked_up_by: "SVC-0001"
status: "done: SVC-0001, D-89"
---

Two things for whoever puts the stages in order.

The Steps work out the Function changes themselves (D-81). `map::lay_out` should get them from the Steps, so that they are worked out once.

A Diff with no Files has no Steps, and `EmptyChange` comes back. It can still have problems, such as a path that was refused (D-44). Hand those on with the error, so that it doesn't read as if nothing had changed.
