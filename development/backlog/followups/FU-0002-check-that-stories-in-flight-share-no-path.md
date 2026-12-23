---
id: FU-0002
picked_up_by: ""
status: "open"
---

Two stories that could be built at the same time should not list the same path. Polyphony's lint checks this. PLAT-0002 leaves it out: with two builders at a time the Orchestrator can compare two lists by eye. The 35 stories were checked once with Polyphony's own functions on Dec 23, 2026, and shared nothing but crate manifests (D-41). Add the check if a third builder is ever allowed, or if two stories collide.
